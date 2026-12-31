#![allow(clippy::needless_return)]
//! This is used to paste over normal reading of the Rules files and building them into the code for web assembly (WASM) which
//! can't do file system access. For the latter, the Rules directory is zipped up.

use std::path::{Path, PathBuf};
use crate::errors::*;
use cfg_if::cfg_if;

#[allow(unused_imports)]
use log::{debug};


// The zipped files are needed by WASM builds.
// However, they are also useful for other builds because there really isn't another good way to get at the rules.
// Other build scripts can extract these files and unzip to their needed locations.
// I'm not thrilled with this solution as it seems hacky, but I don't know another way for crates to allow for each access to data.
cfg_if! {
    if #[cfg(any(target_family = "wasm", feature = "include-zip"))] {
        use std::cell::RefCell;
        use std::collections::HashSet;
        use std::io::{Cursor, Read};
        use std::sync::LazyLock;
        use zip::ZipArchive;

        /// Embedded ZIP with one entry per YAML file, e.g. Rules/Languages/en/definitions.yaml.
        /// Downloadable Rules archives use a different layout with nested language ZIPs.
        pub static ZIPPED_RULE_FILES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/rules.zip"));

        // The build script generates this archive. Clones share its index but have independent cursors.
        static RULES: LazyLock<ZipArchive<Cursor<&[u8]>>> = LazyLock::new(|| {
            return ZipArchive::new(Cursor::new(ZIPPED_RULE_FILES)).expect("invalid embedded rules.zip");
        });

        // ZIP entries contain files only. Infer the directories once for preference lookups.
        static DIRECTORIES: LazyLock<HashSet<PathBuf>> = LazyLock::new(|| {
            let mut dirs = HashSet::new();
            for name in RULES.file_names() {
                let name = name.expect("invalid embedded rule path");
                for parent in Path::new(name.as_ref()).ancestors().skip(1) {
                    if parent.as_os_str().is_empty() || !dirs.insert(parent.to_path_buf()) {
                        break;
                    }
                }
            }
            return dirs;
        });

        fn canonicalize_path_separators(path: &Path) -> String {
            return path.to_str().unwrap_or_default().replace('\\', "/");
        }

        pub fn is_file_shim(path: &Path) -> bool {
            return RULES.index_for_name(&canonicalize_path_separators(path)).is_some();
        }

        pub fn is_dir_shim(path: &Path) -> bool {
            return DIRECTORIES.contains(Path::new(&canonicalize_path_separators(path)));
        }

        /// List matching files directly in this directory, excluding regional subdirectories.
        pub fn find_files_in_dir_that_ends_with_shim(dir: &Path, ending: &str) -> Vec<String> {
            let dir = canonicalize_path_separators(dir);
            let prefix = format!("{}/", dir.trim_end_matches('/'));
            let mut files = Vec::new();
            for name in RULES.file_names() {
                let name = name.expect("invalid embedded rule path");
                if let Some(file) = name.strip_prefix(&prefix)
                    && file.ends_with(ending) && !file.contains('/') {
                    files.push(file.to_string());
                }
            }
            return files;
        }

        pub fn find_all_dirs_shim(dir: &Path, found_dirs: &mut Vec<PathBuf>) {
            let dir = canonicalize_path_separators(dir);
            for path in DIRECTORIES.iter() {
                if path.starts_with(&dir) && !path.ends_with("SharedRules") {
                    found_dirs.push(path.clone());
                }
            }
        }

        pub fn canonicalize_shim(path: &Path) -> std::io::Result<PathBuf> {
            use std::ffi::OsStr;
            let dot_dot = OsStr::new("..");
            let mut result = PathBuf::new();
            for part in path.iter() {
                if dot_dot == part {
                    result.pop();
                } else {
                    result.push(part);
                }
            }
            return Ok(result);
        }
        
        /// Read the file at 'path' and return its contents as a String
        pub fn read_to_string_shim(path: &Path) -> Result<String> {
            // Parser symbol tables read rules before anything else has opened the archive.
            if FILES.with(|files| files.borrow().is_empty()) {
                initialize_static_vars()?;
            }
            let path = canonicalize_shim(path).unwrap();        // can't fail
            let file_name = canonicalize_path_separators(&path);
            // Is this the debugging override?
            if let Some(contents) = OVERRIDE_FILE_NAME.with(|override_name| {
                if file_name == override_name.borrow().as_str() {
                    // debug!("override read_to_string_shim: {}",file_name);
                    return OVERRIDE_FILE_CONTENTS.with(|contents| return Some(contents.borrow().clone()));
                } else {
                    return None;
                }
            }) {
                return Ok(contents);
            };

            let mut archive = RULES.clone();
            let mut file = archive.by_name(&file_name)
                .with_context(|| format!("could not open {file_name} in embedded rules.zip"))?;
            let mut contents = String::new();
            file.read_to_string(&mut contents)?;
            return Ok(contents);
        }

        // PreferenceManager already resolved this directory. The files are ready to read.
        pub fn zip_extract_shim(_dir: &Path, _zip_file_name: &str) -> Result<bool> {
            return Ok(false);
        }

        thread_local! {
            // For debugging rules files (mainly nav file) via MathCATDemo
            static OVERRIDE_FILE_NAME: RefCell<String> = RefCell::new("".to_string());
            static OVERRIDE_FILE_CONTENTS: RefCell<String> = RefCell::new("".to_string());
        }
        pub fn override_file_for_debugging_rules(file_name: &str, file_contents: &str) {
            // file_name should be path name starting at Rules dir: e.g, "Rules/en/navigate.yaml"
            OVERRIDE_FILE_NAME.with(|name| *name.borrow_mut() = canonicalize_path_separators(Path::new(file_name)));
            OVERRIDE_FILE_CONTENTS.with(|contents| *contents.borrow_mut() = file_contents.to_string());
            crate::interface::set_rules_dir("Rules").unwrap();       // force reinitialization after the change
        }
    } else {
        use std::collections::{HashMap, HashSet};
        use std::sync::RwLock;

        static IN_MEMORY_FILES: RwLock<Option<HashMap<String, String>>> = RwLock::new(None);
        static IN_MEMORY_DIRS: RwLock<Option<HashSet<String>>> = RwLock::new(None);

        pub fn add_in_memory_file(path: &str, content: &str) {
            {
                let mut files = IN_MEMORY_FILES.write().unwrap();
                files.get_or_insert_with(HashMap::new).insert(get_in_memory_key(Path::new(path)), content.to_string());
            }

            let path_obj = Path::new(path);
            {
                let mut dirs = IN_MEMORY_DIRS.write().unwrap();
                let dirs = dirs.get_or_insert_with(HashSet::new);
                for parent in path_obj.ancestors().skip(1) {
                    let parent_str = get_in_memory_key(parent);
                    if !parent_str.is_empty() {
                        dirs.insert(parent_str);
                    }
                }
            }
        }

        pub fn canonicalize_shim(path: &Path) -> std::io::Result<PathBuf> {
            use std::ffi::OsStr;
            let dot = OsStr::new(".");
            let dot_dot = OsStr::new("..");
            let mut result = PathBuf::new();
            for part in path.iter() {
                if dot == part {
                    continue;
                } else if dot_dot == part {
                    result.pop();
                } else {
                    result.push(part);
                }
            }
            return Ok(result);
        }

        fn get_in_memory_key(path: &Path) -> String {
            canonicalize_shim(path).unwrap_or_else(|_| path.to_path_buf()).to_str().unwrap_or_default().to_string()
        }

        pub fn is_file_shim(path: &Path) -> bool {
            if IN_MEMORY_FILES.read().unwrap().as_ref().is_some_and(|f| f.contains_key(&get_in_memory_key(path))) {
                return true;
            }
            return path.is_file();
        }
        
        pub fn is_dir_shim(path: &Path) -> bool {
            if IN_MEMORY_DIRS.read().unwrap().as_ref().is_some_and(|d| d.contains(&get_in_memory_key(path))) {
                return true;
            }
            return path.is_dir();
        }
        
        pub fn find_files_in_dir_that_ends_with_shim(dir: &Path, ending: &str) ->  Vec<String> {
            // keys are canonical (no trailing separator), so comparing parents matches only direct children
            let dir_key = get_in_memory_key(dir);
            let dir_path = Path::new(&dir_key);
            let mut answer = Vec::new();
            if let Some(files) = IN_MEMORY_FILES.read().unwrap().as_ref() {
                for file_name in files.keys() {
                    let file_path = Path::new(file_name);
                    if file_path.parent() == Some(dir_path) && file_name.ends_with(ending) {
                        let name = file_path.file_name().unwrap_or_default().to_str().unwrap_or_default();
                        answer.push(name.to_string());
                    }
                }
            }
            if !answer.is_empty() {
                return answer;
            }

            match dir.read_dir() {
                Err(_) => return vec![],    // empty
                Ok(read_dir) => {
                    let mut answer = Vec::new();
                    for dir_entry in read_dir.flatten() {
                        let file_name = dir_entry.file_name();
                        let file_name = file_name.to_string_lossy().to_string();
                        if file_name.ends_with(ending) {
                            // this could be (e.g.) xxx_Rules.yaml or it could be subdir/xxx_Rules.yaml
                            let file_name = file_name.split_once(std::path::MAIN_SEPARATOR).map(|(_, after)| after).unwrap_or(&file_name);
                            answer.push( file_name.to_string() );
                        }
                    }
                    return answer;
                }
            }
        }

        pub fn find_all_dirs_shim(dir: &Path, found_dirs: &mut Vec<PathBuf> ) {
            // FIX: this doesn't work for subdirectories that haven't been unzipped yet
            assert!(dir.is_dir(), "find_all_dirs_shim called with non-directory path: {}", dir.display());
            let mut found_rules_file = false;
            if let Ok(entries) = std::fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_dir() {
                        // skip "SharedRules" directory
                        if let Some(dir_name) = path.file_name() &&
                           dir_name.to_str().unwrap_or_default() != "SharedRules" {
                            find_all_dirs_shim(&path, found_dirs);
                        }
                    } else {
                        let file_name = path.file_name().unwrap_or_default().to_str().unwrap_or_default();
                        if !found_rules_file &&
                           (file_name.starts_with("unicode") || file_name.starts_with("definitions") || file_name.ends_with("_Rules.yaml") || file_name.ends_with(".zip")) {
                            found_dirs.push(path.parent().unwrap().to_path_buf());
                            // FIX: hack to get around not unzipping files and having zh/tw not found
                            if file_name == "zh.zip" {
                                let tw_dir = path.parent().unwrap().join("tw");
                                if !found_dirs.contains(&tw_dir) {
                                    found_dirs.push(tw_dir.to_path_buf());
                                }
                            }
                            found_rules_file = true;
                        }
                    }
                }
            }
        }
        
        // Tests extract language/braille zips in parallel. During extraction, individual YAML
        // files can briefly exist in a partially-written state (created/truncated before the
        // full contents are flushed). Guard both extraction and YAML reads with the same lock
        // so readers never observe truncated YAML.
        use std::sync::Mutex;
        static RULES_ZIP_EXTRACT_LOCK: Mutex<()> = Mutex::new(());

        fn should_lock_rules_yaml_path(path: &Path) -> bool {
            let s = path.to_string_lossy();
            let is_yaml = s.ends_with(".yaml") || s.ends_with(".yml");
            if !is_yaml {
                return false;
            }
            return s.contains("Rules/Languages/") || s.contains("Rules\\Languages\\")
                || s.contains("Rules/Braille/") || s.contains("Rules\\Braille\\");
        }

        /// Packaged `Rules.zip` stores each braille code and language as
        /// `<name>/<name>.zip`. A direct read of `LaTeX/unicode-full.yaml` has to
        /// unpack that zip first; speech does this when a code is selected, but
        /// the parsers read the YAML on their own.
        fn extract_packed_rules_yaml(path: &Path) {
            if path.is_file() {
                return;
            }
            let Some(dir) = path.parent() else {
                return;
            };
            let Some(name) = dir.file_name().and_then(|s| s.to_str()) else {
                return;
            };
            let zip_name = format!("{name}.zip");
            if dir.join(&zip_name).is_file() {
                let _ = zip_extract_shim(dir, &zip_name);
            }
        }

        pub fn read_to_string_shim(path: &Path) -> Result<String> {
            if let Some(content) = IN_MEMORY_FILES.read().unwrap().as_ref().and_then(|f| f.get(&get_in_memory_key(path)).cloned()) {
                return Ok(content);
            }

            extract_packed_rules_yaml(path);

            let path = match path.canonicalize() {
                Ok(path) => path,
                Err(_) => path.to_path_buf(),
            };
            debug!("Reading file '{}'", path.display());
            if should_lock_rules_yaml_path(&path) {
                let _guard = RULES_ZIP_EXTRACT_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
                match std::fs::read_to_string(&path) {
                    Ok(str) => return Ok(str),
                    Err(e) => bail!("Read error while trying to read {}: {}", path.display(), e),
                }
            } else {
                match std::fs::read_to_string(&path) {
                    Ok(str) => return Ok(str),
                    Err(e) => bail!("Read error while trying to read {}: {}", path.display(), e),
                }
            }
        }

        pub fn zip_extract_shim(dir: &Path, zip_file_name: &str) -> Result<bool> {
            let zip_file = dir.join(zip_file_name);
            return match std::fs::read(zip_file) {
                Err(e) => {
                    // no zip file? -- maybe started out with all the files unzipped? See if there is a .yaml file
                    let yaml_files = find_files_in_dir_that_ends_with_shim(dir, ".yaml");
                    if yaml_files.is_empty() {
                        bail!("{}", e)
                    } else {
                        Ok(false)
                    }
                },
                Ok(contents) => {
                    let _guard = RULES_ZIP_EXTRACT_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
                    let archive = std::io::Cursor::new(contents);
                    let mut zip_archive = zip::ZipArchive::new(archive).unwrap();
                    zip_archive.extract(dir).expect("Zip extraction failed");
                    Ok(true)
                },
            };
        }
    }
}

/// compare with config at the top of the file
#[cfg(all(test, feature = "include-zip"))]
mod embedded_tests {
    use super::*;

    /// Even a minimal build embeds English fallback rules as directly readable YAML.
    #[test]
    fn embedded_rules_are_flat() {
        let en = Path::new("Rules/Languages/en");
        let file = en.join("ClearSpeak_Rules.yaml");
        assert!(!read_to_string_shim(&file).unwrap().is_empty());              // Read English fallback rules without prior setup.
        assert!(is_file_shim(&file));                                          // Recognize the YAML path as a file.
        assert!(is_dir_shim(en));                                              // Infer the English directory from its files.
        assert!(!is_file_shim(&en.join("en.zip")));                            // Ensure the old nested archive is gone.
        assert!(!is_dir_shim(Path::new("Rules/Languages/zz")));                // Exclude the test-only language.
        assert!(find_files_in_dir_that_ends_with_shim(en, "_Rules.yaml")
            .iter().any(|name| name == "ClearSpeak_Rules.yaml"));              // Include ClearSpeak in the English style listing.
    }

    /// Regional styles should be listed only in their own directory.
    #[cfg(feature = "lang-zh")]
    #[test]
    fn embedded_regional_styles_are_scoped() {
        let zh = Path::new("Rules/Languages/zh");
        assert!(is_dir_shim(&zh.join("cn")));                                  // Recognize the regional directory.
        assert!(find_files_in_dir_that_ends_with_shim(zh, "_Rules.yaml")
            .iter().all(|name| !name.contains('/')));                          // Keep regional files out of the parent listing.
        assert!(!find_files_in_dir_that_ends_with_shim(&zh.join("cn"), "_Rules.yaml").is_empty()); // List regional styles in cn.
    }
}

#[cfg(all(test, not(any(target_family = "wasm", feature = "include-zip"))))]
mod tests {
    use super::*;
    use std::fs::{self, File};
    use std::io::Write;
    use tempfile::Builder;

    fn write_zip_file(dir: &Path, zip_name: &str, archived_file_name: &str, contents: &str) {
        let zip_path = dir.join(zip_name);
        let zip_file = File::create(zip_path).unwrap();
        let mut zip = zip::write::ZipWriter::new(zip_file);
        let options = zip::write::SimpleFileOptions::default();
        zip.start_file(archived_file_name, options).unwrap();
        zip.write_all(contents.as_bytes()).unwrap();
        zip.finish().unwrap();
    }

    /// Verifies the normal extraction path: when a requested zip file exists,
    /// `zip_extract_shim` unpacks it into the target directory and reports that
    /// extraction occurred.
    #[test]
    fn zip_extract_shim_extracts_when_zip_exists() {
        let yaml_path = "some/nested/path/rules.yaml";
        let test_dir = Builder::new().prefix("mathcat-shim-zip-success-").tempdir().unwrap();
        write_zip_file(test_dir.path(), "en.zip", yaml_path, "hello");

        let extracted: bool = zip_extract_shim(test_dir.path(), "en.zip").unwrap();
        assert!(extracted); // zip was extracted
        assert_eq!("hello", fs::read_to_string(test_dir.path().join(yaml_path)).unwrap());
    }

    /// Verifies the filesystem fallback path: if the zip is missing but YAML
    /// files already exist, `zip_extract_shim` should not fail and should return
    /// `false` to indicate that no extraction was needed.
    #[test]
    fn zip_extract_shim_returns_false_when_yaml_files_already_exist() {
        let test_dir = Builder::new().prefix("mathcat-shim-zip-fallback-").tempdir().unwrap();
        fs::write(test_dir.path().join("foo.yaml"), "x: y").unwrap(); // dummy yaml

        let extracted: bool = zip_extract_shim(test_dir.path(), "missing.zip").unwrap();
        assert!(!extracted); // nothing was extracted
    }

    /// Verifies the hard error path: if neither the zip file nor any YAML files
    /// are present, `zip_extract_shim` must return an error so callers can treat
    /// the rules directory as invalid.
    #[test]
    fn zip_extract_shim_errors_when_zip_and_yaml_missing() {
        let test_dir = Builder::new().prefix("mathcat-shim-zip-error-").tempdir().unwrap();
        let result: Result<bool> = zip_extract_shim(test_dir.path(), "missing.zip");

        assert!(result.is_err()); // not true/false, but an error instead
    }

    /// A braille-code directory that only contains `<Name>.zip` still serves the
    /// YAML packed inside it. That is the layout of the CI rules-package job.
    #[test]
    fn read_to_string_shim_extracts_packed_rules_yaml() {
        let test_dir = Builder::new().prefix("mathcat-shim-packed-yaml-").tempdir().unwrap();
        let code_dir = test_dir.path().join("LaTeX");
        fs::create_dir(&code_dir).unwrap();
        write_zip_file(&code_dir, "LaTeX.zip", "unicode-full.yaml", "packed: true\n");

        let yaml = code_dir.join("unicode-full.yaml");
        assert!(!yaml.is_file());
        assert_eq!("packed: true\n", read_to_string_shim(&yaml).unwrap());
        assert!(yaml.is_file());
    }

    /// Verifies both `read_to_string_shim` outcomes in one test run:
    /// reading an existing file succeeds with exact contents, and reading a
    /// missing file returns an error.
    #[test]
    fn read_to_string_shim_reads_file_and_reports_missing_file() {
        let test_dir = Builder::new().prefix("mathcat-shim-read-").tempdir().unwrap();

        let existing_file = test_dir.path().join("sample.yaml");
        fs::write(&existing_file, "test-value").unwrap();

        assert_eq!("test-value", read_to_string_shim(&existing_file).unwrap());
        assert!(read_to_string_shim(&test_dir.path().join("does-not-exist.yaml")).is_err());
    }

    /// Listing a directory in the in-memory file system returns only its direct children. A file in a subdirectory
    /// (e.g., "zh/cn/Regional_Rules.yaml") or in a sibling directory that shares the name prefix ("zh-x") is not listed,
    /// and a trailing separator on the directory does not change the result.
    #[test]
    fn in_memory_listing_is_direct_children_only() {
        add_in_memory_file("virtual-listing/zh/ClearSpeak_Rules.yaml", "x: y");
        add_in_memory_file("virtual-listing/zh/cn/Regional_Rules.yaml", "x: y");
        add_in_memory_file("virtual-listing/zh-x/Sibling_Rules.yaml", "x: y");

        let found = find_files_in_dir_that_ends_with_shim(Path::new("virtual-listing/zh"), "_Rules.yaml");
        assert_eq!(found, vec!["ClearSpeak_Rules.yaml".to_string()]);

        let found_with_separator = find_files_in_dir_that_ends_with_shim(Path::new("virtual-listing/zh/"), "_Rules.yaml");
        assert_eq!(found_with_separator, found);
    }

    #[test]
    fn in_memory_filesystem_shim() {
        add_in_memory_file("virtual/rules/Languages/en/test_Rules.yaml", "key: value");
        let file_path = Path::new("virtual/rules/Languages/en/test_Rules.yaml");
        let dir_path = Path::new("virtual/rules/Languages/en");

        assert!(is_file_shim(file_path));
        assert!(is_dir_shim(dir_path));
        assert_eq!(read_to_string_shim(file_path).unwrap(), "key: value");

        let found = find_files_in_dir_that_ends_with_shim(dir_path, "_Rules.yaml");
        assert_eq!(found, vec!["test_Rules.yaml".to_string()]);
    }
}
