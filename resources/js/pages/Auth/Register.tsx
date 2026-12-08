import { AuthField, AuthLayout, AuthSubmit } from "@/components/AuthLayout";
import { Form, Link } from "@inertiajs/react";

export default function Register() {
  return (
    <AuthLayout title="メンバー登録" description="組織から共有されたキーを入力して登録してください。">
      <Form action="/register" method="post" resetOnError={["password", "password_confirmation", "organization_key"]} className="mt-8 space-y-5">
        {({ errors, processing }) => (
          <>
            <AuthField name="name" label="表示名" autoComplete="name" error={errors.name} />
            <AuthField name="member_code" label="メンバー ID" autoComplete="username" error={errors.member_code} />
            <AuthField name="password" label="パスワード" type="password" autoComplete="new-password" error={errors.password} />
            <AuthField name="password_confirmation" label="パスワード（確認）" type="password" autoComplete="new-password" error={errors.password_confirmation} />
            <AuthField name="organization_key" label="組織キー" type="password" autoComplete="off" error={errors.organization_key} />
            <AuthSubmit processing={processing} label="登録する" />
          </>
        )}
      </Form>
      <p className="mt-6 text-center text-sm text-stone-500">登録済みの方は <Link href="/login" className="font-medium text-emerald-800 underline underline-offset-4">ログイン</Link></p>
    </AuthLayout>
  );
}
