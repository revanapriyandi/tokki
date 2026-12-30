CREATE TABLE IF NOT EXISTS events (
    key         TEXT PRIMARY KEY,
    tool        TEXT NOT NULL,
    model       TEXT NOT NULL,
    session     TEXT NOT NULL,
    project     TEXT NOT NULL,
    account     TEXT,
    ts          INTEGER NOT NULL,
    input       INTEGER NOT NULL,
    cache_read  INTEGER NOT NULL,
    write_5m    INTEGER NOT NULL,
    write_1h    INTEGER NOT NULL,
    output      INTEGER NOT NULL,
    thinking    INTEGER NOT NULL
) WITHOUT ROWID;
-- Memuat semua kolom ringkasan, jadi rentang panjang tidak perlu membuka tabelnya baris demi baris.
CREATE INDEX IF NOT EXISTS events_time ON events (
    ts, tool, model, project, session, input, cache_read, write_5m, write_1h, output, thinking
);

CREATE TABLE IF NOT EXISTS files (
    path     TEXT PRIMARY KEY,
    size     INTEGER NOT NULL,
    mtime    INTEGER NOT NULL,
    position INTEGER NOT NULL,
    state    TEXT NOT NULL
) WITHOUT ROWID;

CREATE TABLE IF NOT EXISTS limits (
    account     TEXT NOT NULL,
    window      TEXT NOT NULL,
    minutes     INTEGER NOT NULL,
    used        REAL NOT NULL,
    resets_at   INTEGER,
    observed_at INTEGER NOT NULL,
    origin      TEXT NOT NULL,
    PRIMARY KEY (account, window)
) WITHOUT ROWID;

-- Perubahan limit dari waktu ke waktu, untuk grafik dan perkiraan.
CREATE TABLE IF NOT EXISTS limit_history (
    account     TEXT NOT NULL,
    window      TEXT NOT NULL,
    observed_at INTEGER NOT NULL,
    used        REAL NOT NULL,
    PRIMARY KEY (account, window, observed_at)
) WITHOUT ROWID;

CREATE TABLE IF NOT EXISTS checks (
    account         TEXT PRIMARY KEY,
    enabled         INTEGER NOT NULL DEFAULT 1,
    outcome         TEXT,
    plan            TEXT,
    checked_at      INTEGER,
    next_at         INTEGER NOT NULL DEFAULT 0,
    quiet_streak    INTEGER NOT NULL DEFAULT 0,
    failures        INTEGER NOT NULL DEFAULT 0,
    credential_mark INTEGER NOT NULL DEFAULT 0
) WITHOUT ROWID;

-- Kapan sebuah akun mulai menjadi akun aktif di alatnya.
CREATE TABLE IF NOT EXISTS active_accounts (
    tool    TEXT NOT NULL,
    since   INTEGER NOT NULL,
    account TEXT NOT NULL,
    PRIMARY KEY (tool, since)
) WITHOUT ROWID;

CREATE TABLE IF NOT EXISTS notices (key TEXT PRIMARY KEY) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS kv (key TEXT PRIMARY KEY, value TEXT NOT NULL) WITHOUT ROWID;

-- Akun yang ditemukan tetapi belum ada di sini belum pernah dikonfirmasi pengguna.
CREATE TABLE IF NOT EXISTS consents (account TEXT PRIMARY KEY, allowed INTEGER NOT NULL) WITHOUT ROWID;

-- Akun yang dihapus pengguna dari daftar. Login di alat aslinya masih ada, jadi tanpa ini akunnya muncul lagi.
CREATE TABLE IF NOT EXISTS removed_accounts (account TEXT PRIMARY KEY) WITHOUT ROWID;

CREATE TABLE IF NOT EXISTS connections (
    id         TEXT PRIMARY KEY,
    tool       TEXT NOT NULL,
    name       TEXT NOT NULL,
    location   TEXT NOT NULL,
    managed    INTEGER NOT NULL,
    created_at INTEGER NOT NULL
) WITHOUT ROWID;
