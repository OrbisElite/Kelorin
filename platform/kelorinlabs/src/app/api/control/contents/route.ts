import { NextResponse } from "next/server";
import { z } from "zod";
import { currentUser } from "@/lib/auth";
import { ensureSeed } from "@/lib/seed";
import { getDb, type ContentRow } from "@/lib/db";

export async function GET() {
  await ensureSeed();
  const user = await currentUser();
  if (!user || user.role !== "control") {
    return NextResponse.json({ error: "Control Panel access required." }, { status: 403 });
  }
  const rows = getDb()
    .prepare("SELECT * FROM contents ORDER BY updated_at DESC")
    .all() as ContentRow[];
  return NextResponse.json({ contents: rows });
}

const writeSchema = z.object({
  slug: z.string().min(1).max(120).regex(/^[a-z0-9-]+$/),
  title: z.string().min(1).max(200),
  body: z.string().min(1).max(100000),
  status: z.enum(["draft", "published", "archived"]),
});

export async function POST(request: Request) {
  await ensureSeed();
  const user = await currentUser();
  if (!user || user.role !== "control") {
    return NextResponse.json({ error: "Control Panel access required." }, { status: 403 });
  }
  const body = writeSchema.safeParse(await request.json());
  if (!body.success) {
    return NextResponse.json({ error: "Invalid content payload." }, { status: 400 });
  }
  const db = getDb();
  try {
    const result = db
      .prepare(
        `INSERT INTO contents (slug, title, body, status, updated_by, updated_at)
         VALUES (?, ?, ?, ?, ?, datetime('now'))`
      )
      .run(body.data.slug, body.data.title, body.data.body, body.data.status, user.id);
    db.prepare(
      `INSERT INTO audit_log (actor_id, action, detail) VALUES (?, 'content.create', ?)`
    ).run(user.id, body.data.slug);
    const row = db.prepare("SELECT * FROM contents WHERE id = ?").get(Number(result.lastInsertRowid));
    return NextResponse.json({ content: row });
  } catch {
    return NextResponse.json({ error: "Slug already exists." }, { status: 409 });
  }
}
