export interface AuthUser {
    id: number;
    name: string;
    email: string;
    avatar: string | null;
    permissions: string[];
}

export interface SharedProps {
    name: string;
    status: string | null;
    auth: {
        user: AuthUser | null;
    };
    [key: string]: unknown;
}

export interface PaginationLink {
    url: string | null;
    label: string;
    active: boolean;
}

export interface Paginated<T> {
    data: T[];
    links: PaginationLink[];
    total: number;
    current_page: number;
    last_page: number;
}
