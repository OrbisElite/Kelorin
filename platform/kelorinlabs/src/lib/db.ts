import Database from "better-sqlite3";
import fs from "fs";
import path from "path";

const dataDir = path.join(process.cwd(), "data");
const dbPath = path.join(dataDir, "kelorinlabs.sqlite");

function open() {
  if (!fs.existsSync(dataDir)) {
    fs.mkdirSync(dataDir, { recursive: true });
  }
  const db = new Database(dbPath);
  db.pragma("journal_mode = WAL");
  db.exec(`
    CREATE TABLE IF NOT EXISTS users (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      email TEXT NOT NULL UNIQUE,
      password_hash TEXT NOT NULL,
      display_name TEXT NOT NULL,
      account_type TEXT NOT NULL CHECK(account_type IN ('personal','corporate')),
      organization TEXT,
      developer_id TEXT NOT NULL UNIQUE,
      role TEXT NOT NULL DEFAULT 'developer' CHECK(role IN ('developer','control')),
      created_at TEXT NOT NULL DEFAULT (datetime('now'))
    );
    CREATE TABLE IF NOT EXISTS contents (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      slug TEXT NOT NULL UNIQUE,
      title TEXT NOT NULL,
      body TEXT NOT NULL,
      status TEXT NOT NULL CHECK(status IN ('draft','published','archived')),
      updated_at TEXT NOT NULL DEFAULT (datetime('now')),
      updated_by INTEGER REFERENCES users(id)
    );
    CREATE TABLE IF NOT EXISTS audit_log (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      actor_id INTEGER NOT NULL,
      action TEXT NOT NULL,
      detail TEXT NOT NULL,
      created_at TEXT NOT NULL DEFAULT (datetime('now'))
    );
  `);
  return db;
}

declare global {
  var __kelorinDb: Database.Database | undefined;
}

export function getDb() {
  if (!global.__kelorinDb) {
    global.__kelorinDb = open();
  }
  return global.__kelorinDb;
}

export type AccountType = "personal" | "corporate";
export type Role = "developer" | "control";
export type ContentStatus = "draft" | "published" | "archived";

export type UserRow = {
  id: number;
  email: string;
  password_hash: string;
  display_name: string;
  account_type: AccountType;
  organization: string | null;
  developer_id: string;
  role: Role;
  created_at: string;
};

export type ContentRow = {
  id: number;
  slug: string;
  title: string;
  body: string;
  status: ContentStatus;
  updated_at: string;
  updated_by: number | null;
};

export function generateDeveloperId(db: Database.Database): string {
  for (let attempt = 0; attempt < 32; attempt += 1) {
    const id = String(Math.floor(10000000 + Math.random() * 90000000));
    const exists = db.prepare("SELECT 1 FROM users WHERE developer_id = ?").get(id);
    if (!exists) {
      return id;
    }
  }
  throw new Error("Could not allocate a unique Developer ID");
}
