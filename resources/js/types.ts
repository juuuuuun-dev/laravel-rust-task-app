export type AuthUser = {
    id: number;
    name: string;
    email: string;
};

export type SharedProps = {
    auth: { user: AuthUser | null };
};
