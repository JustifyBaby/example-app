import z from "zod";

export const BlogFormSchema = z.object({
  title: z.string().length(255, { error: "1～255文字で入力してください。" }),
  body: z.string().min(10, { error: "最低10文字で内容を入力してください。" }),
});

export const BlogSchema = z.object({
  id: z.string(),
  title: z.string(),
  body: z.string(),
  author: z.string().nullable(),
  authors: z.array(z.object({ id: z.number(), name: z.string() })),
  editors: z.array(z.object({ id: z.number(), name: z.string() })),
  created_at: z.string(),
  updated_at: z.string(),
  updated_by: z.string().nullable(),
});
