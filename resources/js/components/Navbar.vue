<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { Moon, Sun, LayoutDashboard } from 'lucide-vue-next';
import { computed } from 'vue';

import { home, login, register, dashboard } from '@/routes';
import { Button } from '@/components/ui/button';
import { useAppearance } from '@/composables/useAppearance';

const props = defineProps<{
    canLogin?: boolean;
    canRegister?: boolean;
}>();

const { appearance, updateAppearance } = useAppearance();

const toggleTheme = () => {
    updateAppearance(appearance.value === 'dark' ? 'light' : 'dark');
};

const page = usePage();
const user = computed(() => page.props.auth?.user);

const navLinks = [
    { name: 'Features', href: '#features' },
    { name: 'Stack', href: '#stack' },
    { name: 'Pricing', href: '#pricing' },
];
</script>

<template>
    <nav class="w-full py-4 px-6 md:px-12 flex items-center justify-between border-b border-white/10 backdrop-blur-md fixed top-0 z-50 bg-white/80 dark:bg-zinc-950/80 transition-colors duration-300">
        <!-- Logo -->
        <!-- Logo -->
        <Link :href="home()" class="flex items-center gap-2 group">
            <img src="/images/logo.svg" alt="LetsDeploy Logo" class="w-10 h-10 rounded-lg group-hover:scale-110 transition-transform shadow-md shadow-blue-500/20" />
            <span class="text-xl font-bold bg-clip-text text-transparent bg-gradient-to-r from-blue-600 to-indigo-600 dark:from-blue-400 dark:to-indigo-400">
                LetsDeploy
            </span>
        </Link>

        <!-- Desktop Links -->
        <div class="hidden md:flex items-center gap-8">
            <a v-for="link in navLinks" :key="link.name" :href="link.href" class="text-sm font-medium text-zinc-600 dark:text-zinc-400 hover:text-blue-600 dark:hover:text-blue-400 transition-colors">
                {{ link.name }}
            </a>
        </div>

        <!-- Right Side -->
        <div class="flex items-center gap-4">
            <!-- Theme Toggle -->
            <button @click="toggleTheme" class="p-2 rounded-full hover:bg-slate-100 dark:hover:bg-zinc-800 text-slate-500 dark:text-slate-400 transition-colors">
                <Sun v-if="appearance === 'dark'" class="w-5 h-5" />
                <Moon v-else class="w-5 h-5" />
            </button>

            <!-- Auth Buttons -->
            <template v-if="user">
                <Link :href="dashboard.url()">
                    <Button variant="outline" class="gap-2 border-blue-200 dark:border-blue-900 text-blue-700 dark:text-blue-300 hover:bg-blue-50 dark:hover:bg-blue-900/20">
                        <LayoutDashboard class="w-4 h-4" />
                        Dashboard
                    </Button>
                </Link>
            </template>
            <template v-else>
                <Link :href="login.url()" v-if="canLogin">
                    <Button variant="ghost" size="sm" class="hidden md:inline-flex text-slate-600 dark:text-slate-300">
                        Sign In
                    </Button>
                </Link>
                <Link :href="register.url()" v-if="canRegister">
                    <Button size="sm" class="bg-blue-600 hover:bg-blue-700 text-white shadow-lg shadow-blue-500/20">
                        Get Started
                    </Button>
                </Link>
            </template>
        </div>
    </nav>
</template>
