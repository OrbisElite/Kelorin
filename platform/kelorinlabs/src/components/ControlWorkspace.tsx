"use client";

import { FormEvent, useState } from "react";

type Content = {
  id: number;
  slug: string;
  title: string;
  body: string;
  status: "draft" | "published" | "archived";
  updated_at: string;
};

export function ControlWorkspace({ initial }: { initial: Content[] }) {
  const [contents, setContents] = useState(initial);
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);

  async function refresh() {
    const response = await fetch("/api/control/contents");
    const data = await response.json();
    if (response.ok) {
      setContents(data.contents);
    }
  }

  async function createContent(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setBusy(true);
    setError("");
    const form = new FormData(event.currentTarget);
    const response = await fetch("/api/control/contents", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        slug: String(form.get("slug") || ""),
        title: String(form.get("title") || ""),
        body: String(form.get("body") || ""),
        status: String(form.get("status") || "draft"),
      }),
    });
    const data = await response.json();
    setBusy(false);
    if (!response.ok) {
      setError(data.error || "Create failed.");
      return;
    }
    event.currentTarget.reset();
    await refresh();
  }

  async function setStatus(id: number, status: Content["status"]) {
    setBusy(true);
    await fetch(`/api/control/contents/${id}`, {
      method: "PATCH",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ status }),
    });
    setBusy(false);
    await refresh();
  }

  async function remove(id: number) {
    if (!window.confirm("Delete this content permanently?")) {
      return;
    }
    setBusy(true);
    await fetch(`/api/control/contents/${id}`, { method: "DELETE" });
    setBusy(false);
    await refresh();
  }

  return (
    <div className="mt-10 grid gap-8 lg:grid-cols-[1.1fr_0.9fr]">
      <section className="space-y-4">
        {contents.map((item) => (
          <article key={item.id} className="rounded-3xl border border-[var(--line)] bg-[rgba(16,24,38,0.8)] p-5">
            <div className="flex items-start justify-between gap-4">
              <div>
                <p className="text-xs tracking-[0.25em] text-[var(--muted)]">{item.slug}</p>
                <h2 className="mt-2 text-xl">{item.title}</h2>
                <p className="mt-2 text-sm text-[var(--muted)]">{item.body}</p>
                <p className="mt-3 text-xs uppercase tracking-[0.2em] text-[var(--accent)]">{item.status}</p>
              </div>
              <div className="flex flex-col gap-2">
                <button disabled={busy} onClick={() => setStatus(item.id, "draft")} className="rounded-full border border-[var(--line)] px-3 py-1 text-xs">
                  Draft
                </button>
                <button disabled={busy} onClick={() => setStatus(item.id, "published")} className="rounded-full border border-[var(--line)] px-3 py-1 text-xs">
                  Publish
                </button>
                <button disabled={busy} onClick={() => setStatus(item.id, "archived")} className="rounded-full border border-[var(--line)] px-3 py-1 text-xs">
                  Archive
                </button>
                <button disabled={busy} onClick={() => remove(item.id)} className="rounded-full border border-[var(--danger)] px-3 py-1 text-xs text-[var(--danger)]">
                  Delete
                </button>
              </div>
            </div>
          </article>
        ))}
      </section>

      <section className="rounded-3xl border border-[var(--line)] bg-[rgba(16,24,38,0.8)] p-6">
        <h2 className="text-xl" style={{ fontFamily: "var(--font-display), sans-serif" }}>
          Create content
        </h2>
        <form onSubmit={createContent} className="mt-5 space-y-3">
          <input name="slug" placeholder="slug" required className="w-full rounded-xl border border-[var(--line)] bg-[var(--ink)] px-4 py-3" />
          <input name="title" placeholder="Title" required className="w-full rounded-xl border border-[var(--line)] bg-[var(--ink)] px-4 py-3" />
          <textarea name="body" placeholder="Body" required rows={6} className="w-full rounded-xl border border-[var(--line)] bg-[var(--ink)] px-4 py-3" />
          <select name="status" className="w-full rounded-xl border border-[var(--line)] bg-[var(--ink)] px-4 py-3">
            <option value="draft">draft</option>
            <option value="published">published</option>
            <option value="archived">archived</option>
          </select>
          {error ? <p className="text-sm text-[var(--danger)]">{error}</p> : null}
          <button disabled={busy} className="w-full rounded-full bg-[var(--accent)] px-6 py-3 font-medium text-[#04110e] disabled:opacity-60">
            Save
          </button>
        </form>
      </section>
    </div>
  );
}
