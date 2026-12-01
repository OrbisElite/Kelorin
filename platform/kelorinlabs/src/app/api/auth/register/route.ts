import { NextResponse } from "next/server";
import { z } from "zod";
import { createSession, hashPassword, publicUser } from "@/lib/auth";
import { ensureSeed } from "@/lib/seed";
import { generateDeveloperId, getDb } from "@/lib/db";

const schema = z.object({
  email: z.string().email().max(320),
  password: z.string().min(8).max(200),
  displayName: z.string().min(2).max(120),
  accountType: z.enum(["personal", "corporate"]),
  organization: z.string().max(200).optional(),
});

export async function POST(request: Request) {
  await ensureSeed();
  const body = schema.safeParse(await request.json());
  if (!body.success) {
    return NextResponse.json({ error: "Invalid registration payload." }, { status: 400 });
  }
  const { email, password, displayName, accountType, organization } = body.data;
  if (accountType === "corporate" && !organization?.trim()) {
    return NextResponse.json({ error: "Corporate accounts require an organization name." }, { status: 400 });
  }
  const db = getDb();
  const existing = db.prepare("SELECT id FROM users WHERE email = ?").get(email.toLowerCase());
  if (existing) {
    return NextResponse.json({ error: "Email is already registered." }, { status: 409 });
  }
  const passwordHash = await hashPassword(password);
  const developerId = generateDeveloperId(db);
  const result = db
    .prepare(
      `INSERT INTO users (email, password_hash, display_name, account_type, organization, developer_id, role)
       VALUES (?, ?, ?, ?, ?, ?, 'developer')`
    )
    .run(
      email.toLowerCase(),
      passwordHash,
      displayName,
      accountType,
      accountType === "corporate" ? organization?.trim() || null : null,
      developerId
    );
  const user = db.prepare("SELECT * FROM users WHERE id = ?").get(Number(result.lastInsertRowid)) as never;
  await createSession(Number(result.lastInsertRowid));
  return NextResponse.json({ user: publicUser(user) });
}
