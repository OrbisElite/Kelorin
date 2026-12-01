import { getDb, generateDeveloperId } from "./db";
import { hashPassword } from "./auth";

export async function ensureSeed() {
  const db = getDb();
  const existing = db.prepare("SELECT id FROM users WHERE email = ?").get("control@orbiselite.com");
  if (existing) {
    return;
  }
  const passwordHash = await hashPassword("orbis-control-change-me");
  const developerId = generateDeveloperId(db);
  const insert = db.transaction(() => {
    db.prepare(
      `INSERT OR IGNORE INTO users (email, password_hash, display_name, account_type, organization, developer_id, role)
       VALUES (?, ?, ?, 'corporate', 'Orbis Elite, Inc.', ?, 'control')`
    ).run("control@orbiselite.com", passwordHash, "Orbis Elite Control", developerId);
    db.prepare(
      `INSERT OR IGNORE INTO contents (slug, title, body, status, updated_by)
       VALUES ('welcome', 'Welcome to Kelorin Labs', 'Kelorin is an independent language by Orbis Elite. Local CLI use needs no account.', 'published', 1)`
    ).run();
  });
  insert();
}
