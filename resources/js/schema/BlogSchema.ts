import z from "zod";

export const BlogFormSchema = z.object({
  title: z.string(),
  body: z.string(),
});

export const BlogSchema = z
  .object({
    id: z.string(),
    createdAt: z.date().transform((d) => d.toLocaleString()),
  })
  .extend(BlogFormSchema);
