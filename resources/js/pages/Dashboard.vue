<script setup lang="ts">
import { Head, usePage } from '@inertiajs/vue3';
import { ref, computed } from 'vue';
import { Plus, Server, Database, Activity, ExternalLink, FileText } from 'lucide-vue-next';

import AppLayout from '@/layouts/AppLayout.vue';
import { dashboard } from '@/routes';
import projectsRoutes from '@/routes/projects';
import { type BreadcrumbItem, type Plan, type Project } from '@/types';
import CreateProjectWizard from '@/components/CreateProjectWizard.vue';

import { Button } from '@/components/ui/button';
import { Badge } from '@/components/ui/badge';

const props = defineProps<{
    plans: Plan[];
    projects: Project[]; 
}>();

const breadcrumbs: BreadcrumbItem[] = [
    {
        title: 'Dashboard',
        href: dashboard.url(),
    },
];

const showWizard = ref(false);

const onProjectCreated = () => {
    // Project created successfully, modal will close.
    // Inertia will handle the page update via redirect.
};

const getStackIcon = (stack: string) => {
    const map: Record<string, string> = {
        laravel: 'https://laravel.com/img/logomark.min.svg',
        express: 'https://upload.wikimedia.org/wikipedia/commons/6/64/Expressjs.png',
        'fast-api': 'https://fastapi.tiangolo.com/img/logo-margin/logo-teal.png',
        flask: 'https://upload.wikimedia.org/wikipedia/commons/3/3c/Flask_logo.svg',
        'nest-js': 'https://upload.wikimedia.org/wikipedia/commons/a/a8/NestJS.svg',
        django: 'https://upload.wikimedia.org/wikipedia/commons/7/75/Django_logo.svg',
        react: 'https://upload.wikimedia.org/wikipedia/commons/a/a7/React-icon.svg',
        vue: 'https://upload.wikimedia.org/wikipedia/commons/9/95/Vue.js_Logo_2.svg',
        angular: 'https://angular.io/assets/images/logos/angular/angular.svg',
        svelte: 'https://upload.wikimedia.org/wikipedia/commons/1/1b/Svelte_Logo.svg',
        'next-js': 'https://assets.vercel.com/image/upload/v1662130559/nextjs/Icon_light_background.png',
        'nuxt-js': 'https://upload.wikimedia.org/wikipedia/commons/a/ae/Nuxt_logo.svg',
        'html-css-js': 'https://upload.wikimedia.org/wikipedia/commons/6/61/HTML5_logo_and_wordmark.svg',
    };
    return map[stack] || '';
};

const hasPlan = computed(() => !!page.props.auth.user.plan_id);

import { usePage, router } from '@inertiajs/vue3';
const page = usePage();

const selectPlan = (planId: number) => {
    router.put('/user/plan', { plan_id: planId }, {
        preserveScroll: true,
        onSuccess: () => {
             // Optional toast here?
        }
    });
};
</script>

<template>
    <Head title="Dashboard" />

    <AppLayout :breadcrumbs="breadcrumbs">
        <div class="flex flex-col h-full space-y-8 p-8">

            <!-- SECTION 1: NO PLAN (Upsell) -->
            <div v-if="!hasPlan" class="max-w-5xl mx-auto w-full text-center space-y-12 animate-in fade-in slide-in-from-bottom-4 duration-700">
                <div class="space-y-4">
                    <h2 class="text-4xl font-extrabold text-slate-900 dark:text-white">Unlock your deployment powers</h2>
                    <p class="text-xl text-slate-600 dark:text-slate-400">Select a plan to start creating projects. Upgrade, downgrade, or cancel anytime.</p>
                </div>

                <div class="grid grid-cols-1 md:grid-cols-3 gap-8 text-left">
                     <div v-for="plan in plans" :key="plan.id" @click="selectPlan(plan.id)" class="p-8 rounded-3xl border border-slate-200 dark:border-zinc-800 bg-white dark:bg-zinc-900 shadow-xl hover:shadow-2xl transition-all hover:scale-105 hover:border-blue-500 cursor-pointer group">
                        <div class="flex justify-between items-start">
                             <div>
                                 <h3 class="text-lg font-bold text-slate-900 dark:text-white">{{ plan.name }}</h3>
                                 <div class="mt-2 flex items-baseline gap-1">
                                    <span class="text-3xl font-extrabold text-slate-900 dark:text-white">{{ plan.price || 'Free' }}</span>
                                    <span class="text-sm text-slate-500" v-if="plan.price > 0">/mo</span>
                                </div>
                             </div>
                             <div class="w-10 h-10 rounded-full bg-blue-100 dark:bg-blue-900/30 flex items-center justify-center text-blue-600 group-hover:bg-blue-600 group-hover:text-white transition-colors">
                                <span class="font-bold">+</span>
                             </div>
                        </div>
                        <ul class="mt-6 space-y-3 text-sm text-slate-600 dark:text-slate-400">
                            <li>{{ plan.ram }}GB RAM</li>
                            <li>{{ plan.projects_allowed || 1 }} Projects</li>
                            <li>{{ plan.storage || 10 }}GB Storage</li>
                        </ul>
                     </div>
                </div>
            </div>

            <!-- SECTION 2: HAS PLAN -->
            <div v-else class="w-full space-y-6">
                <!-- Header -->
                <div class="flex items-center justify-between">
                    <div>
                        <h1 class="text-2xl font-bold tracking-tight">Projects</h1>
                        <p class="text-slate-500 dark:text-slate-400">Manage and deploy your applications.</p>
                    </div>
                    <Button @click="showWizard = true" class="bg-blue-600 hover:bg-blue-700">
                        <Plus class="w-4 h-4 mr-2" /> New Project
                    </Button>
                </div>

                <!-- Empty State -->
                <div v-if="projects.length === 0" class="flex flex-col items-center justify-center py-20 border-2 border-dashed border-slate-200 dark:border-zinc-800 rounded-3xl bg-slate-50/50 dark:bg-zinc-900/20">
                    <div class="w-16 h-16 rounded-full bg-blue-100 dark:bg-blue-900/20 flex items-center justify-center mb-4">
                        <Server class="w-8 h-8 text-blue-600 dark:text-blue-400" />
                    </div>
                    <h3 class="text-lg font-semibold mb-2">No projects yet</h3>
                    <p class="text-slate-500 mb-6 max-w-sm text-center">It's quiet here. Too quiet. Launch your first rocket into the cloud!</p>
                    <Button @click="showWizard = true" variant="outline">Create Project</Button>
                </div>

                <!-- Projects Grid -->
                <div v-else class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
                    <div v-for="project in projects" :key="project.id" class="group relative bg-white dark:bg-zinc-900 border border-slate-200 dark:border-zinc-800 rounded-2xl p-6 hover:shadow-lg transition-all hover:border-blue-400">
                        <!-- Status Dot -->
                        <div class="absolute top-6 right-6 flex items-center gap-2">
                             <div class="w-2.5 h-2.5 rounded-full bg-green-500 animate-pulse"></div>
                             <span class="text-[6px] font-medium text-slate-500 uppercase">Running</span>
                        </div>

                        <!-- Role Badge -->
                        <div class="absolute top-6 left-6" v-if="project.pivot?.role">
                            <Badge variant="secondary" class="uppercase text-[6px] tracking-wider">{{ project.pivot.role }}</Badge>
                        </div>

                        <div class="flex items-center gap-4 mb-6">
                            <div class="w-12 h-12 rounded-xl bg-slate-100 dark:bg-zinc-800 flex items-center justify-center p-2">
                                <img :src="getStackIcon(project.stack || 'node')" class="w-full h-full object-contain" />
                            </div>
                            <div>
                                <h3 class="font-bold text-lg leading-tight">{{ project.name }}</h3>
                                <div class="flex items-center gap-2 text-xs text-slate-500 mt-1">
                                    <span class="font-mono bg-slate-100 dark:bg-zinc-800 px-1.5 py-0.5 rounded">main</span>
                                    <span>•</span>
                                    <span>2m ago</span>
                                </div>
                            </div>
                        </div>

                        <div class="space-y-3">
                            <div class="flex items-center justify-between text-sm p-3 bg-slate-50 dark:bg-zinc-800/50 rounded-lg group-hover:bg-blue-50 dark:group-hover:bg-blue-900/10 transition-colors">
                                <span class="text-slate-500 flex items-center gap-2"><Activity class="w-4 h-4" /> CPU Usage</span>
                                <span class="font-bold font-mono">12%</span>
                            </div>
                            <div class="flex items-center justify-between text-sm p-3 bg-slate-50 dark:bg-zinc-800/50 rounded-lg group-hover:bg-blue-50 dark:group-hover:bg-blue-900/10 transition-colors">
                                <span class="text-slate-500 flex items-center gap-2"><Database class="w-4 h-4" /> Memory</span>
                                <span class="font-bold font-mono">128MB</span>
                            </div>
                        </div>

                        <div class="mt-6 flex gap-3">
                            <!-- Manage -->
                            <Button @click="router.visit(projectsRoutes.show.url({ project: project.id }))" class="flex-1 bg-white hover:bg-slate-50 text-slate-700 border border-slate-200 shadow-sm dark:bg-zinc-800 dark:text-slate-200 dark:border-zinc-700 dark:hover:bg-zinc-700">
                                Manage
                            </Button>

                            <!-- Logs -->
                            <Button @click="router.visit(projectsRoutes.logs.url({ project: project.id }))" variant="outline" size="icon" title="View Logs">
                                <FileText class="w-4 h-4" />
                            </Button>

                             <!-- Visit -->
                             <Button class="flex-1 bg-blue-600 hover:bg-blue-700 text-white shadow-lg shadow-blue-500/20">
                                Visit <ExternalLink class="w-4 h-4 ml-2" />
                            </Button>
                        </div>
                    </div>
                </div>
            </div>
        </div>

        <CreateProjectWizard
            :open="showWizard"
            @update:open="showWizard = $event"
            @created="onProjectCreated"
        />
    </AppLayout>
</template>
