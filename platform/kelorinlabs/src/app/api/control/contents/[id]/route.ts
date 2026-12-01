import { NextResponse } from "next/server";
import { z } from "zod";
import { currentUser } from "@/lib/auth";
import { ensureSeed } from "@/lib/seed";
import { getDb } from "@/lib/db";

const patchSchema = z.object({
  title: z.string().min(1).max(200).optional(),
  body: z.string().min(1).max(100000).optional(),
  status: z.enum(["draft", "published", "archived"]).optional(),
});

type Params = { params: Promise<{ id: string }> };

export async function PATCH(request: Request, { params }: Params) {
  await ensureSeed();
  const user = await currentUser();
  if (!user || user.role !== "control") {
    return NextResponse.json({ error: "Control Panel access required." }, { status: 403 });
  }
  const id = Number((await params).id);
  const body = patchSchema.safeParse(await request.json());
  if (!body.success || !Number.isFinite(id)) {
    return NextResponse.json({ error: "Invalid update." }, { status: 400 });
  }
  const db = getDb();
  const existing = db.prepare("SELECT * FROM contents WHERE id = ?").get(id);
  if (!existing) {
    return NextResponse.json({ error: "Not found." }, { status: 404 });
  }
  const next = { ...(existing as Record<string, unknown>), ...body.data };
  db.prepare(
    `UPDATE contents SET title = ?, body = ?, status = ?, updated_by = ?, updated_at = datetime('now') WHERE id = ?`
  ).run(next.title, next.body, next.status, user.id, id);
  db.prepare(
    `INSERT INTO audit_log (actor_id, action, detail) VALUES (?, 'content.update', ?)`
  ).run(user.id, String(id));
  return NextResponse.json({ content: db.prepare("SELECT * FROM contents WHERE id = ?").get(id) });
}

export async function DELETE(_request: Request, { params }: Params) {
  await ensureSeed();
  const user = await currentUser();
  if (!user || user.role !== "control") {
    return NextResponse.json({ error: "Control Panel access required." }, { status: 403 });
  }
  const id = Number((await params).id);
  const db = getDb();
  const result = db.prepare("DELETE FROM contents WHERE id = ?").run(id);
  if (result.changes === 0) {
    return NextResponse.json({ error: "Not found." }, { status: 404 });
  }
  db.prepare(
    `INSERT INTO audit_log (actor_id, action, detail) VALUES (?, 'content.delete', ?)`
  ).run(user.id, String(id));
  return NextResponse.json({ ok: true });
}
