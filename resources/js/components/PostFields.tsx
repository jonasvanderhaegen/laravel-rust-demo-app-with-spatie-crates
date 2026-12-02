import Field from './Field';

export interface Translated {
    [locale: string]: string | undefined;
}

export interface PostContent {
    slug: string;
    title: Translated;
    excerpt: Translated;
    body: Translated;
    tags: string;
}

interface Props {
    locales: string[];
    post?: PostContent;
    errors: Record<string, string>;
}

export default function PostFields({ locales, post, errors }: Props) {
    return (
        <>
            <Field label="Slug" name="slug" defaultValue={post?.slug} required error={errors.slug} />
            <Field
                label="Tags"
                name="tags"
                placeholder="Rust, Web Development"
                defaultValue={post?.tags}
                error={errors.tags}
            />
            {locales.map((locale) => (
                <fieldset key={locale} className="flex flex-col gap-4 rounded-md border border-[#19140035] p-4">
                    <legend className="px-1 text-sm font-medium uppercase">{locale}</legend>
                    <Field
                        label="Title"
                        name={`title[${locale}]`}
                        defaultValue={post?.title[locale]}
                        error={errors[`title.${locale}`]}
                    />
                    <Field
                        label="Excerpt"
                        name={`excerpt[${locale}]`}
                        defaultValue={post?.excerpt[locale]}
                        error={errors[`excerpt.${locale}`]}
                    />
                    <label className="flex flex-col gap-1.5 text-sm">
                        <span className="font-medium">Body (Markdown)</span>
                        <textarea
                            name={`body[${locale}]`}
                            rows={12}
                            defaultValue={post?.body[locale]}
                            className="rounded-md border border-[#19140035] px-3 py-2 font-mono text-sm outline-none focus:border-[#1b1b18]"
                        />
                        {errors[`body.${locale}`] && (
                            <span className="text-xs text-red-600">{errors[`body.${locale}`]}</span>
                        )}
                    </label>
                </fieldset>
            ))}
        </>
    );
}
