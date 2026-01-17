import { InertiaLinkProps } from '@inertiajs/vue3';
import type { LucideIcon } from 'lucide-vue-next';

export interface Auth {
    user: User;
}

export interface BreadcrumbItem {
    title: string;
    href: string;
}

export interface NavItem {
    title: string;
    href: NonNullable<InertiaLinkProps['href']>;
    icon?: LucideIcon;
    isActive?: boolean;
}

export type AppPageProps<
    T extends Record<string, unknown> = Record<string, unknown>,
> = T & {
    name: string;
    auth: Auth;
    sidebarOpen: boolean;
    [key: string]: unknown;
};

export interface User {
    id: number;
    name: string;
    email: string;
    avatar?: string;
    email_verified_at: string | null;
    created_at: string;
    updated_at: string;
    role?: string; // If flattened from pivot
    pivot?: {
        role: string;
    };
    [key: string]: unknown; // This allows for additional properties...
}

export type BreadcrumbItemType = BreadcrumbItem;

export type ResolvedAppearance = 'light' | 'dark';
export type Appearance = ResolvedAppearance | 'system';

export interface Plan {
    id: number;
    name: string;
    description?: string;
    price: number;
    ram: number;
    projects_allowed?: number;
    storage?: number;
    features?: string[];
    [key: string]: unknown;
}

export interface Repository {
    id: number;
    project_id: number;
    provider: string; // 'github' | 'gitlab' etc
    url: string;
    branch: string;
    token?: string;
    last_commit?: string;
    created_at?: string;
    updated_at?: string;
}

export interface Project {
    id: number;
    user_id: number;
    plan_id: number;
    name: string;
    type: string; // ProjectType enum value
    stack: string; // ProjectStack enum value
    subdomain: string;
    ram_allocated?: number;
    storage_allocated?: number;
    status: string; // ProjectStatus enum value
    database_type?: string;
    repository?: Repository;
    // Pivot data when fetching via relation
    pivot?: {
        role: string;
        user_id: number;
        project_id: number;
    };
    members?: User[];
    created_at: string;
    updated_at: string;
    [key: string]: unknown;
}
