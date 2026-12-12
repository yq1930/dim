//! The first start after the rename from Dim moves what the app kept under
//! its earlier identifier to the current one: the data folder with the
//! sessions, settings and sign-ins, the WebKit storage with the interface
//! preferences, and the caches. Sessions record absolute paths below the data
//! folder (a folderless session's own folder, the command output it owns), so
//! the move rewrites those too. A step that cannot finish leaves things where
//! they were and the app keeps using them, so no start loses data.

use rusqlite::{Connection, TransactionBehavior};
use std::{
    fs, io,
    path::{Path, PathBuf},
    time::Duration,
};

/// Each current identifier with the one the app had before.
const RENAMED: [(&str, &str); 1] = [("com.yetang.lacus", "com.yetang.dim")];

/// The data folder to use: `home`, the folder of `identifier`, once what the
/// app kept under its earlier identifier has moved there; else the earlier
/// folder, which stays in use until a later start can move it.
pub fn home(identifier: &str, home: PathBuf) -> PathBuf {
    let Some(earlier) = RENAMED
        .iter()
        .find(|(current, _)| *current == identifier)
        .map(|(_, earlier)| *earlier)
    else {
        return home;
    };
    // `~/Library/Application Support/<identifier>`: WebKit and Caches are
    // beside Application Support.
    if let Some(library) = home.parent().and_then(Path::parent) {
        for folder in ["WebKit", "Caches"] {
            let from = library.join(folder).join(earlier);
            if let Err(error) = move_folder(&from, &library.join(folder).join(identifier)) {
                eprintln!("Lacus could not move {}: {error}", from.display());
            }
        }
    }
    if let Some(user) = std::env::var_os("HOME").filter(|home| !home.is_empty()) {
        remove_shell_output(Path::new(&user));
    }
    let Some(previous) = home.parent().map(|parent| parent.join(earlier)) else {
        return home;
    };
    if home.exists() || !previous.is_dir() {
        return home;
    }
    match move_data(&previous, &home) {
        Ok(()) => home,
        Err(error) => {
            eprintln!("Lacus keeps its data in {}: {error}", previous.display());
            previous
        }
    }
}

/// Renames `from` to `to` unless `from` is gone or `to` is already there.
fn move_folder(from: &Path, to: &Path) -> io::Result<()> {
    if !from.is_dir() || to.symlink_metadata().is_ok() {
        return Ok(());
    }
    fs::rename(from, to)
}

/// Moves the data folder and the paths its sessions recorded; on an error
/// the folder is where it was.
fn move_data(previous: &Path, home: &Path) -> Result<(), String> {
    // A local service an earlier start left running still owns the folder;
    // holding its database lock keeps one from starting during the move.
    let _lease = match fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(previous.join("rust/dimcode.sqlite.lock"))
    {
        Ok(lock) => {
            lock.try_lock()
                .map_err(|_| "its local service is still running".to_owned())?;
            Some(lock)
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(error.to_string()),
    };
    fs::rename(previous, home).map_err(|error| error.to_string())?;
    let database = home.join("rust/dimcode.sqlite");
    if database.is_file()
        && let Err(error) = rewrite_paths(&database, previous, home)
    {
        if let Err(back) = fs::rename(home, previous) {
            // The data stays in `home`; only the recorded paths are stale.
            eprintln!(
                "Lacus moved its data but kept earlier paths ({error}) and could not move it back: {back}"
            );
            return Ok(());
        }
        return Err(error);
    }
    // The daemon's process-name link to the earlier executable; the service
    // links the current one under its own name.
    let _ = fs::remove_file(home.join("rust/dimcode-server"));
    Ok(())
}

/// Rewrites the absolute paths below `from` that sessions recorded to the
/// same paths below `to`: a session's folder, kept in its configuration and
/// in the catalog, and the command output it owns. The conversation itself
/// keeps what it said.
fn rewrite_paths(database: &Path, from: &Path, to: &Path) -> Result<(), String> {
    let (Some(from), Some(to)) = (from.to_str(), to.to_str()) else {
        return Err("the data folder path is not UTF-8".into());
    };
    // The separator keeps a sibling such as `<from>.backup` out.
    let (from, to) = (format!("{from}/"), format!("{to}/"));
    let quoted = |text: &str| {
        serde_json::to_string(text)
            .map(|json| json[1..json.len() - 1].to_owned())
            .map_err(|error| error.to_string())
    };
    let (from_json, to_json) = (quoted(&from)?, quoted(&to)?);
    let failed = |error: rusqlite::Error| error.to_string();
    let mut connection = Connection::open(database).map_err(failed)?;
    connection
        .busy_timeout(Duration::from_secs(5))
        .map_err(failed)?;
    let transaction = connection
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(failed)?;
    let has_column = |table: &str, column: &str| {
        transaction.query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info(?1) WHERE name = ?2)",
            [table, column],
            |row| row.get::<_, bool>(0),
        )
    };
    for (table, column) in [
        ("session_catalog", "cwd"),
        ("session_output_owners", "path"),
    ] {
        if has_column(table, column).map_err(failed)? {
            transaction
                .execute(
                    &format!(
                        "UPDATE {table} SET {column} = ?2 || substr({column}, length(?1) + 1) \
                         WHERE substr({column}, 1, length(?1)) = ?1"
                    ),
                    [&from, &to],
                )
                .map_err(failed)?;
        }
    }
    if has_column("agent_sessions", "config").map_err(failed)? {
        transaction
            .execute(
                "UPDATE agent_sessions SET config = replace(config, ?1, ?2) WHERE instr(config, ?1) > 0",
                [&from_json, &to_json],
            )
            .map_err(failed)?;
    }
    transaction.commit().map_err(failed)
}

/// Removes `~/.dim/exec`, where the persistent shell wrote before it moved to
/// `~/.lacus/exec`, when it holds only empty folders, then `~/.dim` when
/// nothing else is in it. Any file keeps the folders that contain it.
fn remove_shell_output(user: &Path) {
    let earlier = user.join(".dim");
    let output = earlier.join("exec");
    if output.is_dir() && remove_empty(&output).is_ok() {
        let _ = fs::remove_dir(&earlier);
    }
}

/// Removes `folder` when it and every folder below it holds no file.
fn remove_empty(folder: &Path) -> io::Result<()> {
    let mut empty = true;
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            empty &= remove_empty(&entry.path()).is_ok();
        } else {
            empty = false;
        }
    }
    if !empty {
        return Err(io::Error::other("not empty"));
    }
    fs::remove_dir(folder)
}
