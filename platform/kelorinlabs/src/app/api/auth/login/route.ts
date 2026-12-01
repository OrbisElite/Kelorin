import { NextResponse } from "next/server";
import { z } from "zod";
import { createSession, publicUser, verifyPassword } from "@/lib/auth";
import { ensureSeed } from "@/lib/seed";
import { getDb, type UserRow } from "@/lib/db";

const schema = z.object({
  email: z.string().email(),
  password: z.string().min(1).max(200),
});

export async function POST(request: Request) {
  await ensureSeed();
  const body = schema.safeParse(await request.json());
  if (!body.success) {
    return NextResponse.json({ error: "Invalid credentials payload." }, { status: 400 });
  }
  const db = getDb();
  const user = db
    .prepare("SELECT * FROM users WHERE email = ?")
    .get(body.data.email.toLowerCase()) as UserRow | undefined;
  if (!user || !(await verifyPassword(body.data.password, user.password_hash))) {
    return NextResponse.json({ error: "Email or password is incorrect." }, { status: 401 });
  }
  await createSession(user.id);
  return NextResponse.json({ user: publicUser(user) });
}
