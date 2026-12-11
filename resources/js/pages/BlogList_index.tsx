import type { BlogType } from "@/types/BlogSchema.types";
import { Form, Head, Link } from "@inertiajs/react";

type User = { name: string; is_admin: boolean } | null;

export default function BlogList_index({ blogs, user }: { blogs: BlogType[]; user: User }) {
  return (
    <>
      <Head title="ブログ" />
      <div className="min-h-screen bg-[#f8f8f4] text-stone-800">
        <header className="border-b border-stone-200/80">
          <div className="mx-auto flex max-w-5xl items-center justify-between px-6 py-6 sm:px-10">
            <span className="text-sm font-semibold tracking-[0.18em] text-emerald-900 uppercase">
              The Journal
            </span>
            <nav className="flex items-center gap-4 text-xs text-stone-600 sm:gap-6" aria-label="アカウント">
              {user ? (
                <>
                  <span>{user.name}</span>
                  {user.is_admin && <Link href="/post" className="hover:text-emerald-700">記事を書く</Link>}
                  <Form action="/logout" method="post">
                    <button type="submit" className="cursor-pointer hover:text-emerald-700">ログアウト</button>
                  </Form>
                </>
              ) : (
                <>
                  <Link href="/login" className="hover:text-emerald-700">ログイン</Link>
                  <Link href="/register" className="hover:text-emerald-700">メンバー登録</Link>
                </>
              )}
            </nav>
          </div>
        </header>

        <main className="mx-auto max-w-5xl px-6 pb-24 sm:px-10">
          <div className="border-b border-stone-300 pb-12 pt-20 sm:pb-16 sm:pt-28">
            <p className="mb-5 text-xs font-semibold tracking-[0.22em] text-emerald-700 uppercase">
              Stories &amp; thoughts
            </p>
            <h1 className="font-serif text-5xl tracking-tight text-stone-900 sm:text-7xl">
              Our journal<span className="text-emerald-700">.</span>
            </h1>
            <p className="mt-6 text-sm leading-7 text-stone-500 sm:text-base">
              日々のこと、考えていること。<br />
              ここに少しずつ書き留めていきます。
            </p>
          </div>

          <section aria-labelledby="articles-heading" className="pt-12 sm:pt-16">
            <div className="mb-6 flex items-baseline justify-between gap-4">
              <h2 id="articles-heading" className="font-serif text-3xl text-stone-900">
                Latest stories
              </h2>
              <span className="text-xs tracking-wider text-stone-500">記事一覧</span>
            </div>

            {blogs.length === 0 ? (
              <div className="border-t border-stone-200 py-16 text-center">
                <p className="text-sm text-stone-500">まだ記事はありません。</p>
              </div>
            ) : (
              <div className="divide-y divide-stone-200 border-y border-stone-200">
                {blogs.map((blog) => (
                  <article key={blog.id} className="grid gap-4 py-10 sm:grid-cols-[10rem_1fr] sm:gap-8 sm:py-12">
                    <div className="flex flex-wrap items-center gap-x-3 gap-y-1 text-xs text-stone-500 sm:block sm:space-y-2">
                      <time dateTime={blog.created_at} className="block tracking-wide">
                        {blog.created_at.slice(0, 10).replaceAll("-", ".")}
                      </time>
                      <p>著者: {blog.authors.length ? blog.authors.map((author) => author.name).join("、") : (blog.author ?? "未設定")}</p>
                      {blog.editors.length > 0 && <p>編集: {blog.editors.map((editor) => editor.name).join("、")}</p>}
                      {blog.updated_by && <p>最終更新: {blog.updated_by}</p>}
                    </div>
                    <div className="min-w-0">
                      <h3 className="break-words text-xl font-semibold leading-relaxed text-stone-900 sm:text-2xl">
                        {blog.title}
                      </h3>
                      <p className="mt-4 whitespace-pre-wrap break-words text-sm leading-8 text-stone-600 sm:text-base">
                        {blog.body}
                      </p>
                      {user?.is_admin && <Link href={`/blogs/${encodeURIComponent(blog.id)}/edit`} className="mt-4 inline-block text-sm text-emerald-700">この記事を編集</Link>}
                    </div>
                  </article>
                ))}
              </div>
            )}
          </section>
        </main>

        <footer className="border-t border-stone-200 px-6 py-8 text-center text-xs tracking-wider text-stone-400">
          The Journal
        </footer>
      </div>
    </>
  );
}
