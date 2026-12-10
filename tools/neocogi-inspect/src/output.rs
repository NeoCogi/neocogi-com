//! Report publication and filesystem identity checks for named destinations.

use std::{
    fs::{self, File, FileType, Metadata, Permissions},
    io::{self, Write as _},
    path::{Path, PathBuf},
};

#[cfg(unix)]
use std::os::unix::fs::{FileTypeExt as _, MetadataExt as _, OpenOptionsExt as _};
#[cfg(windows)]
use std::os::windows::{fs::OpenOptionsExt as _, io::AsRawHandle as _};

/// One report destination, with input handles retained for a named output.
pub(crate) struct ReportOutput(Option<NamedOutput>);

impl ReportOutput {
    /// The stream destination has no input file identity requirement.
    pub(crate) const STDOUT: Self = Self(None);

    /// Captures input identities for a named report before opening native images.
    pub(crate) fn for_inspection<'a>(output: Option<PathBuf>, inputs: impl IntoIterator<Item = &'a Path>) -> io::Result<Self> {
        let Some(path) = output else { return Ok(Self::STDOUT) };
        let path = std::path::absolute(path)?;
        let inputs = inputs.into_iter().map(InputFile::open).collect::<io::Result<_>>()?;
        Ok(Self(Some(NamedOutput { path, inputs })))
    }

    /// For named reports, returns the explicit path used to open the input at this index.
    pub(crate) fn inspection_path<'a>(&'a self, index: usize, original: &'a Path) -> &'a Path {
        match &self.0 {
            Some(output) => &output.inputs[index].path,
            None => original,
        }
    }

    /// Writes a complete rendering to the selected file or stdout stream.
    pub(crate) fn publish(self, rendered: &str) -> io::Result<()> {
        let bytes = rendered.as_bytes();
        match self.0 {
            Some(output) => output.publish(bytes),
            None => {
                let mut stdout = io::stdout().lock();
                stdout.write_all(bytes)?;
                stdout.flush()
            }
        }
    }
}

/// A report path and the complete set of explicit inputs it must protect.
struct NamedOutput {
    /// Native destination path qualified before any initializers can change the working directory.
    path: PathBuf,
    /// Holds the original filesystem identities through publication.
    inputs: Vec<InputFile>,
}

impl NamedOutput {
    /// Admits the destination before writing any of the rendered bytes.
    fn publish(self, bytes: &[u8]) -> io::Result<()> {
        Destination::admit(&self.path, &self.inputs)?.write(&self.path, |file| {
            file.write_all(bytes)?;
            file.flush()
        })
    }
}

/// Identity of one explicit input while its open descriptor is held.
struct InputFile {
    /// Absolute native path, shared by identity lookup and image selection.
    path: PathBuf,
    /// Prevents the operating system from recycling this file identity during inspection.
    _open: File,
    /// Comparison key shared with destination admission.
    identity: FileIdentity,
}

impl InputFile {
    /// Opens a regular input in read mode and obtains its filesystem identity.
    fn open(path: &Path) -> io::Result<Self> {
        let open = || -> io::Result<Self> {
            // A bare Unix name must select this file, rather than ask dlopen to search.
            let path = std::path::absolute(path)?;
            let mut options = File::options();
            options.read(true);
            #[cfg(unix)]
            options.custom_flags(libc::O_NONBLOCK);
            let file = options.open(&path)?;
            let metadata = file.metadata()?;
            if !metadata.is_file() {
                return Err(io::Error::new(io::ErrorKind::InvalidInput, "expected a regular input file"));
            }
            let identity = FileIdentity::read(&file, &metadata)?;
            Ok(Self { path, _open: file, identity })
        };
        open().map_err(|error| io::Error::new(error.kind(), format!("cannot identify input {}: {error}", path.display())))
    }
}

/// A destination already checked for kind and explicit input aliases.
enum Destination {
    /// No directory entry was present. Publication must create it exclusively.
    New,
    /// An existing regular report whose portable permissions are retained.
    Existing(Permissions),
    /// A verified Unix character device whose stream accepts direct writes.
    #[cfg(unix)]
    CharacterDevice(File),
}

impl Destination {
    /// Checks the final path without following symlinks, then verifies the opened handle.
    fn admit(path: &Path, inputs: &[InputFile]) -> io::Result<Self> {
        let metadata = match fs::symlink_metadata(path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Self::New),
            Err(error) => return Err(error),
        };
        check_output_kind(metadata.file_type())?;

        let mut options = File::options();
        options.write(true);
        #[cfg(unix)]
        options.custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW);
        #[cfg(windows)]
        {
            use windows_sys::Win32::{
                Foundation::GENERIC_WRITE,
                Storage::FileSystem::{FILE_FLAG_OPEN_REPARSE_POINT, FILE_READ_ATTRIBUTES},
            };
            options
                .access_mode(GENERIC_WRITE | FILE_READ_ATTRIBUTES)
                .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
        }
        let file = options.open(path)?;
        let metadata = file.metadata()?;
        let kind = metadata.file_type();
        check_output_kind(kind)?;
        #[cfg(unix)]
        if kind.is_char_device() {
            return Ok(Self::CharacterDevice(file));
        }
        let identity = FileIdentity::read(&file, &metadata)?;
        if inputs.iter().any(|input| input.identity == identity) {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "output path identifies an inspected input file"));
        }
        let permissions = metadata.permissions();
        if permissions.readonly() {
            return Err(io::Error::new(io::ErrorKind::PermissionDenied, "output file is read-only"));
        }
        // Release this writable handle before the rename, including on Windows.
        Ok(Self::Existing(permissions))
    }

    /// Stages regular bytes on the destination filesystem and publishes only after a successful write.
    fn write(self, path: &Path, write: impl FnOnce(&mut File) -> io::Result<()>) -> io::Result<()> {
        #[cfg(unix)]
        if let Self::CharacterDevice(mut device) = self {
            return write(&mut device);
        }
        let directory = path.parent().filter(|parent| !parent.as_os_str().is_empty()).unwrap_or_else(|| Path::new("."));
        let mut staged = tempfile::NamedTempFile::new_in(directory)?;
        write(staged.as_file_mut())?;
        match self {
            Self::New => staged.persist_noclobber(path),
            Self::Existing(permissions) => {
                staged.as_file().set_permissions(permissions)?;
                staged.persist(path)
            }
            #[cfg(unix)]
            Self::CharacterDevice(_) => unreachable!("devices are written directly"),
        }
        .map(|_| ())
        .map_err(|failure| failure.error)
    }
}

/// Rejects final symlinks and special files outside the supported stream interface.
fn check_output_kind(kind: FileType) -> io::Result<()> {
    if kind.is_file() {
        return Ok(());
    }
    #[cfg(unix)]
    if kind.is_char_device() {
        return Ok(());
    }
    let message = if kind.is_symlink() {
        "output path is a symbolic link"
    } else {
        "unsupported output file type"
    };
    Err(io::Error::new(io::ErrorKind::InvalidInput, message))
}

/// File identity, using the complete native key from a held descriptor.
#[derive(PartialEq, Eq)]
struct FileIdentity {
    /// Device on Unix, volume serial on Windows.
    volume: u64,
    /// Inode on Unix.
    #[cfg(unix)]
    inode: u64,
    /// Full 128-bit file ID on Windows.
    #[cfg(windows)]
    id: [u8; 16],
}

impl FileIdentity {
    /// Derives the identity from metadata obtained from the opened descriptor.
    #[cfg(unix)]
    fn read(_file: &File, metadata: &Metadata) -> io::Result<Self> {
        Ok(Self {
            volume: metadata.dev(),
            inode: metadata.ino(),
        })
    }

    /// Obtains the handle's volume serial and full file ID in one native query.
    #[cfg(windows)]
    fn read(file: &File, _metadata: &Metadata) -> io::Result<Self> {
        use windows_sys::Win32::Storage::FileSystem::{FILE_ID_INFO, FileIdInfo, GetFileInformationByHandleEx};

        let mut info = FILE_ID_INFO::default();
        // SAFETY: The file keeps the handle alive and supplies a writable FILE_ID_INFO of the required size.
        let success = unsafe { GetFileInformationByHandleEx(file.as_raw_handle(), FileIdInfo, (&raw mut info).cast(), size_of::<FILE_ID_INFO>() as u32) };
        if success == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(Self {
            volume: info.VolumeSerialNumber,
            id: info.FileId.Identifier,
        })
    }

    /// Refuses named reports on targets without a supported native identity query.
    #[cfg(not(any(unix, windows)))]
    fn read(_file: &File, _metadata: &Metadata) -> io::Result<Self> {
        Err(io::Error::new(io::ErrorKind::Unsupported, "file identity is unavailable on this platform"))
    }
}

#[cfg(all(test, any(unix, windows)))]
mod tests {
    use super::*;

    #[test]
    fn named_output_refuses_direct_and_hard_link_aliases_of_any_input() {
        let directory = tempfile::tempdir().unwrap();
        let first = directory.path().join("first");
        let second = directory.path().join("second");
        let alias = directory.path().join("linked-report");
        fs::write(&first, b"first input").unwrap();
        fs::write(&second, b"second input").unwrap();
        fs::hard_link(&second, &alias).unwrap();
        for destination in [&first, &second, &alias] {
            let output = ReportOutput::for_inspection(Some(destination.to_path_buf()), [first.as_path(), second.as_path()]).unwrap();
            let error = output.publish("complete report").unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
            assert!(error.to_string().contains("identifies an inspected input file"));
            assert_eq!(fs::read(&first).unwrap(), b"first input");
            assert_eq!(fs::read(&second).unwrap(), b"second input");
            assert_eq!(fs::read(&alias).unwrap(), b"second input");
        }
    }

    #[cfg(unix)]
    #[test]
    fn named_output_refuses_final_symlinks_including_unrelated_reports() {
        let directory = tempfile::tempdir().unwrap();
        let input = directory.path().join("input");
        let unrelated = directory.path().join("report");
        let missing = directory.path().join("missing");
        let destination = directory.path().join("output-link");
        fs::write(&input, b"input").unwrap();
        fs::write(&unrelated, b"previous report").unwrap();
        for target in [&input, &unrelated, &missing] {
            std::os::unix::fs::symlink(target, &destination).unwrap();
            let output = ReportOutput::for_inspection(Some(destination.clone()), [input.as_path()]).unwrap();
            let error = output.publish("complete report").unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
            assert!(error.to_string().contains("symbolic link"));
            assert_eq!(fs::read_link(&destination).unwrap(), *target);
            fs::remove_file(&destination).unwrap();
        }
        assert_eq!(fs::read(&input).unwrap(), b"input");
        assert_eq!(fs::read(&unrelated).unwrap(), b"previous report");
        assert!(!missing.exists());
    }

    #[test]
    fn report_replacement_preserves_permissions_and_other_links() {
        let directory = tempfile::tempdir().unwrap();
        let destination = directory.path().join("report");
        let old_link = directory.path().join("linked-old-report");
        let output = || ReportOutput::for_inspection(Some(destination.clone()), []).unwrap();
        output().publish("previous report").unwrap();
        assert_eq!(fs::read(&destination).unwrap(), b"previous report");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            fs::set_permissions(&destination, Permissions::from_mode(0o640)).unwrap();
        }
        let permissions = fs::metadata(&destination).unwrap().permissions();
        fs::hard_link(&destination, &old_link).unwrap();
        output().publish("replacement").unwrap();
        assert_eq!(fs::read(&destination).unwrap(), b"replacement");
        assert_eq!(fs::metadata(destination).unwrap().permissions(), permissions);
        assert_eq!(fs::read(old_link).unwrap(), b"previous report");
    }

    #[test]
    fn readonly_files_and_directories_are_refused() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("readonly-report");
        fs::write(&path, b"readonly").unwrap();
        let permissions = fs::metadata(&path).unwrap().permissions();
        let mut readonly = permissions.clone();
        readonly.set_readonly(true);
        fs::set_permissions(&path, readonly).unwrap();
        let output = ReportOutput::for_inspection(Some(path.clone()), []).unwrap();
        let result = output.publish("replacement");
        fs::set_permissions(&path, permissions).unwrap();
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::PermissionDenied);
        assert_eq!(fs::read(&path).unwrap(), b"readonly");

        let output = ReportOutput::for_inspection(Some(directory.path().to_path_buf()), []).unwrap();
        assert_eq!(output.publish("replacement").unwrap_err().kind(), io::ErrorKind::InvalidInput);
    }

    #[test]
    fn staging_failure_preserves_the_destination_and_cleans_up() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("report");
        fs::write(&path, b"previous report").unwrap();
        let error = Destination::admit(&path, &[])
            .unwrap()
            .write(&path, |staged| {
                staged.write_all(b"partial report")?;
                Err(io::Error::other("report write refused"))
            })
            .unwrap_err();
        assert_eq!(error.to_string(), "report write refused");
        assert_eq!(fs::read(&path).unwrap(), b"previous report");
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
    }

    #[test]
    fn exclusive_publication_preserves_a_newly_created_destination() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("report");
        let destination = Destination::admit(&path, &[]).unwrap();
        let error = destination
            .write(&path, |staged| {
                staged.write_all(b"complete report")?;
                fs::write(&path, b"other report")
            })
            .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read(&path).unwrap(), b"other report");
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
    }

    #[cfg(unix)]
    #[test]
    fn named_output_can_stream_to_a_character_device() {
        let output = ReportOutput::for_inspection(Some(PathBuf::from("/dev/null")), []).unwrap();
        output.publish("complete report").unwrap();
    }

    #[test]
    fn a_named_report_inspects_the_qualified_input_path() {
        let input = Path::new("Cargo.toml");
        let output = ReportOutput::for_inspection(Some(PathBuf::from("report")), [input]).unwrap();
        assert_eq!(output.inspection_path(0, input), std::path::absolute(input).unwrap());
        assert_eq!(ReportOutput::STDOUT.inspection_path(0, input), input);
    }
}
