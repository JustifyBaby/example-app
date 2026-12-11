import { Head, Link, useForm } from "@inertiajs/react";
import { useState } from "react";

type Member = { id: number; name: string; member_code: string };
type Blog = { id: string; title: string; body: string; author_ids: number[]; editor_ids: number[] };
type Props = { members: Member[]; current_user_id: number; blog: Blog | null };

function MemberPicker({ label, members, selected, onChange }: {
  label: string;
  members: Member[];
  selected: number[];
  onChange: (ids: number[]) => void;
}) {
  const [search, setSearch] = useState("");
  const matches = members.filter((member) =>
    `${member.name} ${member.member_code}`.toLowerCase().includes(search.toLowerCase()),
  );

  return (
    <fieldset className="space-y-3">
      <legend className="text-sm font-semibold text-stone-800">{label}</legend>
      <label className="block text-sm text-stone-600">
        メンバーを検索
        <input value={search} onChange={(event) => setSearch(event.target.value)} className="mt-2 w-full rounded-lg border border-stone-300 px-3 py-2" placeholder="名前またはメンバー ID" />
      </label>
      <div className="max-h-48 space-y-1 overflow-y-auto rounded-lg border border-stone-200 p-2">
        {matches.length === 0 && <p className="p-2 text-sm text-stone-500">該当するメンバーがいません。</p>}
        {matches.map((member) => (
          <label key={member.id} className="flex cursor-pointer items-center gap-3 rounded-md px-2 py-2 text-sm hover:bg-stone-50">
            <input type="checkbox" checked={selected.includes(member.id)} onChange={(event) => onChange(event.target.checked ? [...selected, member.id] : selected.filter((id) => id !== member.id))} />
            <span>{member.name} <span className="text-stone-500">({member.member_code})</span></span>
          </label>
        ))}
      </div>
      <p className="text-xs text-stone-500">選択中: {members.filter((member) => selected.includes(member.id)).map((member) => member.name).join("、") || "なし"}</p>
    </fieldset>
  );
}

export default function BlogPost({ members, current_user_id, blog }: Props) {
  const { data, setData, post, put, processing, errors } = useForm({
    title: blog?.title ?? "",
    body: blog?.body ?? "",
    author_ids: blog?.author_ids ?? [current_user_id],
    editor_ids: blog?.editor_ids ?? [],
  });

  function submit(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (blog) put(`/blogs/${encodeURIComponent(blog.id)}`);
    else post("/post-blog");
  }

  return (
    <main className="min-h-screen bg-stone-50 px-4 py-10 text-stone-900 sm:px-6 sm:py-16">
      <Head title={blog ? "記事を編集" : "ブログを書く"} />
      <div className="mx-auto max-w-3xl">
        <Link href="/" className="text-sm text-emerald-700">← 記事一覧へ</Link>
        <header className="mb-8 mt-8">
          <p className="text-xs font-semibold tracking-[0.2em] text-emerald-700 uppercase">Your story</p>
          <h1 className="mt-3 text-3xl font-bold">{blog ? "記事を編集" : "ブログを書く"}</h1>
        </header>
        <form onSubmit={submit} className="space-y-8 rounded-xl border border-stone-200 bg-white p-5 sm:p-10">
          <div>
            <label htmlFor="title" className="text-sm font-semibold">タイトル</label>
            <input id="title" required maxLength={255} value={data.title} onChange={(event) => setData("title", event.target.value)} className="mt-2 block w-full rounded-lg border border-stone-300 px-3 py-3" />
            {errors.title && <p role="alert" className="mt-2 text-sm text-rose-700">{errors.title}</p>}
          </div>
          <div>
            <label htmlFor="body" className="text-sm font-semibold">本文</label>
            <textarea id="body" required minLength={10} rows={12} value={data.body} onChange={(event) => setData("body", event.target.value)} className="mt-2 block w-full rounded-lg border border-stone-300 px-3 py-3" />
            {errors.body && <p role="alert" className="mt-2 text-sm text-rose-700">{errors.body}</p>}
          </div>
          <MemberPicker label="著者" members={members} selected={data.author_ids} onChange={(ids) => setData("author_ids", ids)} />
          {errors.author_ids && <p role="alert" className="text-sm text-rose-700">{errors.author_ids}</p>}
          <MemberPicker label="編集担当者" members={members} selected={data.editor_ids} onChange={(ids) => setData("editor_ids", ids)} />
          {errors.editor_ids && <p role="alert" className="text-sm text-rose-700">{errors.editor_ids}</p>}
          {Object.entries(errors).filter(([field]) => field.startsWith("author_ids.") || field.startsWith("editor_ids.")).map(([field, message]) => <p key={field} role="alert" className="text-sm text-rose-700">{message}</p>)}
          <button type="submit" disabled={processing} className="rounded-lg bg-emerald-700 px-6 py-3 text-sm font-semibold text-white disabled:opacity-50">{processing ? "保存中…" : "保存する"}</button>
        </form>
      </div>
    </main>
  );
}
