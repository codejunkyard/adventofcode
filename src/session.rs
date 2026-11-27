use rusqlite::{Connection, OpenFlags};
use std::{
    error::Error,
    fs,
    io::Write,
    os::unix::fs::{OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
    process::Command,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub fn get_session_token() -> Result<String> {
    let cache_path = session_cache_path()?;

    // Use the cached token if it already exists.
    if cache_path.exists() {
        let token = fs::read_to_string(&cache_path)?;
        let token = token.trim();

        if !token.is_empty() {
            return Ok(token.to_string());
        }
    }

    // Otherwise, retrieve it from Firefox.
    let token = read_firefox_session_cookie()?;

    // Save it for subsequent executions.
    save_session_token(&cache_path, &token)?;

    Ok(token)
}

fn session_cache_path() -> Result<PathBuf> {
    let home = std::env::var("HOME")?;

    Ok(PathBuf::from(home)
        .join(".config")
        .join("adventofcode")
        .join("session"))
}

fn save_session_token(path: &Path, token: &str) -> Result<()> {
    let directory = path.parent().ok_or("Invalid session cache path")?;

    fs::create_dir_all(directory)?;

    fs::set_permissions(directory, fs::Permissions::from_mode(0o700))?;

    let mut file = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(path)?;

    writeln!(file, "{token}")?;

    fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;

    Ok(())
}

fn read_firefox_session_cookie() -> Result<String> {
    let source = find_firefox_cookies_database()?;

    // Copy the database into the WSL filesystem.
    let snapshot = copy_firefox_database(&source)?;

    let local_db = snapshot.path().join("cookies.sqlite");

    let connection = Connection::open_with_flags(local_db, OpenFlags::SQLITE_OPEN_READ_ONLY)?;

    let token: String = connection.query_row(
        "SELECT value
         FROM moz_cookies
         WHERE name = 'session'
           AND host IN ('.adventofcode.com', 'adventofcode.com')
           AND path = '/'
         LIMIT 1",
        [],
        |row| row.get(0),
    )?;

    if token.trim().is_empty() {
        return Err("Firefox Advent of Code session cookie is empty".into());
    }

    Ok(token)
}

fn copy_firefox_database(source: &Path) -> Result<tempfile::TempDir> {
    let temp_dir = tempfile::tempdir()?;

    let destination = temp_dir.path().join("cookies.sqlite");

    fs::copy(source, &destination)?;

    // Copy the WAL if it exists, since it may contain
    // committed changes not yet checkpointed into the main DB.
    let wal = source.with_file_name("cookies.sqlite-wal");

    if wal.exists() {
        fs::copy(&wal, temp_dir.path().join("cookies.sqlite-wal"))?;
    }

    Ok(temp_dir)
}

fn find_firefox_cookies_database() -> Result<PathBuf> {
    // Allow an explicit database path when automatic discovery
    // is unsuitable (for example, multiple Firefox profiles).
    if let Ok(path) = std::env::var("AOC_FIREFOX_COOKIES_DB") {
        let path = PathBuf::from(path);

        if path.exists() {
            return Ok(path);
        }

        return Err(format!("Firefox database does not exist: {}", path.display()).into());
    }

    // Get the Windows AppData directory.
    let output = Command::new("powershell.exe")
        .args(["-NoProfile", "-Command", "Write-Output $env:APPDATA"])
        .output()?;

    if !output.status.success() {
        return Err("Could not locate Windows AppData directory".into());
    }

    let app_data = String::from_utf8(output.stdout)?.trim().to_string();

    if app_data.is_empty() {
        return Err("Windows AppData directory is empty".into());
    }

    // Convert the Windows path into a WSL path.
    let output = Command::new("wslpath").args(["-u", &app_data]).output()?;

    if !output.status.success() {
        return Err("Could not convert Windows AppData path".into());
    }

    let app_data = String::from_utf8(output.stdout)?.trim().to_string();

    let profiles_directory = PathBuf::from(app_data)
        .join("Mozilla")
        .join("Firefox")
        .join("Profiles");

    if !profiles_directory.exists() {
        return Err("Firefox profiles directory does not exist".into());
    }

    // Search Firefox profiles for a usable Advent of Code cookie.
    for profile in fs::read_dir(profiles_directory)? {
        let profile = profile?;

        let database = profile.path().join("cookies.sqlite");

        if !database.exists() {
            continue;
        }

        // Test the database on a local WSL snapshot rather
        // than opening the Windows database directly.
        if let Ok(snapshot) = copy_firefox_database(&database) {
            let local_db = snapshot.path().join("cookies.sqlite");

            if let Ok(connection) =
                Connection::open_with_flags(local_db, OpenFlags::SQLITE_OPEN_READ_ONLY)
            {
                let has_cookie: bool = connection
                    .query_row(
                        "SELECT EXISTS(
                            SELECT 1
                            FROM moz_cookies
                            WHERE name = 'session'
                              AND host IN (
                                  '.adventofcode.com',
                                  'adventofcode.com'
                              )
                              AND path = '/'
                        )",
                        [],
                        |row| row.get(0),
                    )
                    .unwrap_or(false);

                if has_cookie {
                    return Ok(database);
                }
            }
        }
    }

    Err("No Advent of Code session cookie found in Firefox profiles".into())
}
