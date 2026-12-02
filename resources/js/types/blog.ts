export interface Cover {
    url: string;
    thumb: string;
    webp: string;
}

export interface PostSummary {
    slug: string;
    title: string;
    excerpt: string;
    published_at: string | null;
    tags: string[];
    cover: Cover | null;
}
