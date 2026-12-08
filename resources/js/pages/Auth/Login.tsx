import { AuthField, AuthLayout, AuthSubmit } from "@/components/AuthLayout";
import { Form, Link } from "@inertiajs/react";

export default function Login() {
  return (
    <AuthLayout title="ログイン" description="メンバー ID とパスワードを入力してください。">
      <Form action="/login" method="post" resetOnError={["password"]} className="mt-8 space-y-5">
        {({ errors, processing }) => (
          <>
            <AuthField name="member_code" label="メンバー ID" autoComplete="username" error={errors.member_code} />
            <AuthField name="password" label="パスワード" type="password" autoComplete="current-password" error={errors.password} />
            <AuthSubmit processing={processing} label="ログイン" />
          </>
        )}
      </Form>
      <p className="mt-6 text-center text-sm text-stone-500">初めての方は <Link href="/register" className="font-medium text-emerald-800 underline underline-offset-4">メンバー登録</Link></p>
    </AuthLayout>
  );
}
