import { BlogFormSchema } from "@/schema/BlogSchema";
import { BlogFormType } from "@/types/BlogSchema.types";
import RecordRender from "@/utils/RecordRender";
import { useForm } from "@inertiajs/react";
import { zFormGetter } from "barikata";
import { useState } from "react";

export default function BlogPost() {
  const { data, setData, post, processing, errors } = useForm<BlogFormType>();

  const [invalidMsg, setInvalidMsg] = useState<string | null>(null);

  const appendPostAction = async (fd: FormData) => {
    setInvalidMsg(null);

    const { parsed } = zFormGetter(fd, BlogFormSchema);
    if (!parsed.success) {
      setInvalidMsg(
        parsed.error.issues.map((issue) => issue.message).join(" "),
      );
      return;
    }

    setData({ ...parsed.data });

    const apiUrl = new URL(
      "/post-blog",
      process.env.APP_URL ?? "http://localhost:8000",
    );
    try {
      post(apiUrl.toString());
      console.log(data);
      setInvalidMsg("AAAAA");
    } catch (error) {
      console.log(error);
      setInvalidMsg("通信に失敗しました");
    }
  };

  return (
    <main className="min-h-screen bg-stone-50 px-4 py-10 text-stone-900 sm:px-6 sm:py-16">
      <div className="mx-auto max-w-3xl">
        <header className="mb-8 sm:mb-10">
          <p className="mb-3 text-xs font-semibold tracking-[0.2em] text-emerald-700 uppercase">
            Your story
          </p>
          <h1 className="text-3xl font-bold tracking-tight sm:text-4xl">
            ブログを書く
          </h1>
          <p className="mt-3 text-sm leading-6 text-stone-600 sm:text-base">
            あなたの考えや日々の出来事を、言葉にしてみましょう。
          </p>
        </header>

        <form
          action={appendPostAction}
          className="rounded-2xl border border-stone-200 bg-white p-5 shadow-sm sm:p-10"
        >
          <div className="space-y-8">
            <div>
              <label
                htmlFor="title"
                className="block text-sm font-semibold text-stone-800"
              >
                タイトル{" "}
                <span className="ml-1 text-xs font-normal text-rose-600">
                  必須
                </span>
              </label>
              <input
                type="text"
                name="title"
                id="title"
                required
                placeholder="記事のタイトルを入力"
                className="mt-2 block w-full rounded-xl border border-stone-300 bg-stone-50 px-4 py-3 text-base text-stone-900 outline-none transition placeholder:text-stone-400 focus:border-emerald-600 focus:bg-white focus:ring-4 focus:ring-emerald-100"
              />
            </div>

            <div>
              <label
                htmlFor="body"
                className="block text-sm font-semibold text-stone-800"
              >
                本文{" "}
                <span className="ml-1 text-xs font-normal text-rose-600">
                  必須
                </span>
              </label>
              <textarea
                name="body"
                id="body"
                required
                minLength={10}
                rows={12}
                aria-describedby="body-hint"
                placeholder="ここから本文を書き始めましょう…"
                className="mt-2 block w-full resize-y rounded-xl border border-stone-300 bg-stone-50 px-4 py-3 text-base leading-7 text-stone-900 outline-none transition placeholder:text-stone-400 focus:border-emerald-600 focus:bg-white focus:ring-4 focus:ring-emerald-100"
              />
              <p
                id="body-hint"
                className="mt-2 text-xs leading-5 text-stone-500"
              >
                本文は10文字以上で入力してください。
              </p>
            </div>
          </div>

          {(invalidMsg || Object.keys(errors).length > 0) && (
            <div
              role="alert"
              className="mt-6 rounded-xl border border-rose-200 bg-rose-50 px-4 py-3 text-sm leading-6 text-rose-800"
            >
              {invalidMsg && <p>{invalidMsg}</p>}
              <RecordRender
                recordValue={errors}
                convert={{ title: "タイトル：", body: "本文：" }}
              />
            </div>
          )}

          <div className="mt-8 flex flex-col gap-3 border-t border-stone-100 pt-6 sm:flex-row sm:items-center sm:justify-between">
            <p className="text-xs text-stone-500">
              必須項目を入力してから送信してください。
            </p>
            <button
              type="submit"
              disabled={processing}
              className="inline-flex min-h-12 items-center justify-center rounded-xl bg-emerald-700 px-7 py-3 text-sm font-semibold text-white transition hover:bg-emerald-800 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-emerald-700 disabled:cursor-not-allowed disabled:opacity-60"
            >
              {processing ? "送信中…" : "記事を送信"}
            </button>
          </div>
        </form>
      </div>
    </main>
  );
}
