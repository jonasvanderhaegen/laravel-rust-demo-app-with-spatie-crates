/** A publication date, formatted in UTC so server and client render the same text. */
export default function PublishedDate({ at, locale }: { at: string | null; locale: string }) {
    if (!at) return null;

    return (
        <time dateTime={at} className="text-sm text-[#706f6c]">
            {new Date(at).toLocaleDateString(locale, { dateStyle: 'long', timeZone: 'UTC' })}
        </time>
    );
}
