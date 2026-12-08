import { Head, Link } from "@inertiajs/react";
import type { ReactNode } from "react";

export function AuthLayout({ title, description, children }: { title: string; description: string; children: ReactNode }) {
  return (
    <div className="min-h-screen bg-[#f8f8f4] px-6 py-10 text-stone-800 sm:py-16">
      <Head title={title} />
      <div className="mx-auto max-w-md">
        <Link href="/" className="text-sm font-semibold tracking-[0.18em] text-emerald-900 uppercase">The Journal</Link>
        <main className="mt-14 rounded-2xl border border-stone-200 bg-white p-7 shadow-sm sm:p-10">
          <p className="text-xs font-semibold tracking-[0.2em] text-emerald-700 uppercase">Member account</p>
          <h1 className="mt-4 text-2xl font-semibold text-stone-900">{title}</h1>
          <p className="mt-3 text-sm leading-6 text-stone-500">{description}</p>
          {children}
        </main>
      </div>
    </div>
  );
}

export function AuthField({ name, label, error, type = "text", autoComplete }: { name: string; label: string; error?: string; type?: string; autoComplete?: string }) {
  return (
    <div>
      <label htmlFor={name} className="block text-sm font-medium text-stone-700">{label}</label>
      <input id={name} name={name} type={type} autoComplete={autoComplete} required aria-invalid={!!error} aria-describedby={error ? `${name}-error` : undefined} className="mt-2 block w-full rounded-lg border border-stone-300 bg-stone-50 px-3 py-3 text-sm outline-none focus:border-emerald-700 focus:ring-2 focus:ring-emerald-100" />
      {error && <p id={`${name}-error`} role="alert" className="mt-2 text-sm text-rose-700">{error}</p>}
    </div>
  );
}

export function AuthSubmit({ processing, label }: { processing: boolean; label: string }) {
  return <button type="submit" disabled={processing} className="w-full rounded-lg bg-emerald-800 px-4 py-3 text-sm font-semibold text-white hover:bg-emerald-900 disabled:opacity-50">{processing ? "送信中…" : label}</button>;
}
