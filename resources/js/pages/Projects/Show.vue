<script setup lang="ts">
import { Head, usePage, router } from '@inertiajs/vue3';
import AppLayout from '@/layouts/AppLayout.vue';
import { Card, CardContent, CardHeader, CardTitle, CardDescription, CardFooter } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Badge } from '@/components/ui/badge';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Textarea } from '@/components/ui/textarea'; // Assuming exists, otherwise use textarea
import {
    Database, Trash2, ShieldAlert, Settings, FileCode,
    Activity, Play, Square, RefreshCw, Terminal, Save, Upload, ArrowLeft
} from 'lucide-vue-next';
import { computed, ref } from 'vue';
import projectsRoutes from '@/routes/projects';
import type { Project } from '@/types';

const props = defineProps<{
    project: Project;
}>();

const user = computed(() => usePage().props.auth.user);
const isOwner = computed(() => props.project.user_id === user.value.id);

const activeTab = ref('overview');

const deleteProject = () => {
    if (!confirm('Are you absolutely sure? This action cannot be undone and will permanently delete your project and database.')) {
        return;
    }

    router.delete(projectsRoutes.destroy.url({ project: props.project.id }));
};

const triggerDeployment = () => {
    if(!confirm('Trigger a new deployment?')) return;
    // Mock deployment trigger
    alert('Deployment triggered!');
};

const stopProject = () => {
    if(!confirm('Stop the running instance?')) return;
    // Mock stop
    alert('Stopping instance...');
};

const tabs = [
    { id: 'overview', label: 'Overview', icon: Activity },
    { id: 'env', label: 'Environment', icon: FileCode },
    { id: 'database', label: 'Database', icon: Database },
    { id: 'settings', label: 'Settings', icon: Settings },
];
</script>

<template>
    <Head :title="`Manage ${project.name}`" />

    <AppLayout :breadcrumbs="[{ title: 'Projects', href: '/dashboard' }, { title: project.name, href: '#' }]">
        <div class="mx-8 p-4 md:p-8 space-y-8">
            <!-- Header -->
            <div class="flex flex-col md:flex-row md:items-center justify-between gap-4">
                <div class="flex items-center gap-4">
                    <Button variant="outline" size="icon" @click="router.visit('/dashboard')">
                        <ArrowLeft class="w-4 h-4" />
                    </Button>
                    <div>
                        <h1 class="text-3xl font-bold tracking-tight">{{ project.name }}</h1>
                        <div class="flex items-center gap-3 text-sm text-slate-500 mt-1">
                            <span>{{ project.repository?.url ?? 'No Repo' }}</span>
                            <span>•</span>
                            <span class="font-mono">{{ project.stack }}</span>
                        </div>
                    </div>
                </div>
                <div class="flex items-center gap-2">
                     <div class="flex items-center gap-2 px-3 py-1 bg-green-100 dark:bg-green-900/30 text-green-700 dark:text-green-400 rounded-full text-sm font-medium">
                         <div class="w-2 h-2 rounded-full bg-green-500 animate-pulse"></div>
                         Running
                     </div>
                     <Button @click="router.visit(projectsRoutes.logs.url({ project: project.id }))" variant="outline" class="gap-2">
                        <Terminal class="w-4 h-4" /> Logs
                     </Button>
                     <Button class="gap-2 bg-blue-600 hover:bg-blue-700 text-white">
                        Visit App
                     </Button>
                </div>
            </div>

            <!-- Tabs Navigation -->
            <div class="flex gap-1 border-b border-slate-200 dark:border-zinc-800 overflow-x-auto">
                <button
                    v-for="tab in tabs"
                    :key="tab.id"
                    @click="activeTab = tab.id"
                    class="flex items-center gap-2 px-6 py-3 text-sm font-medium transition-colors border-b-2 whitespace-nowrap"
                    :class="activeTab === tab.id
                        ? 'border-blue-600 text-blue-600 dark:text-blue-400'
                        : 'border-transparent text-slate-500 hover:text-slate-700 dark:text-slate-400 dark:hover:text-slate-200'"
                >
                    <component :is="tab.icon" class="w-4 h-4" />
                    {{ tab.label }}
                </button>
            </div>

            <!-- TAB: OVERVIEW -->
            <div v-if="activeTab === 'overview'" class="space-y-6 animate-in fade-in slide-in-from-bottom-2 duration-300">
                <div class="grid grid-cols-1 md:grid-cols-3 gap-6">
                    <Card>
                        <CardHeader class="pb-2">
                            <CardTitle class="text-sm font-medium text-slate-500 uppercase tracking-wide">CPU Usage</CardTitle>
                        </CardHeader>
                        <CardContent>
                             <div class="text-2xl font-bold">12%</div>
                             <p class="text-xs text-slate-500 mt-1">2 cores allocated</p>
                        </CardContent>
                    </Card>
                    <Card>
                         <CardHeader class="pb-2">
                            <CardTitle class="text-sm font-medium text-slate-500 uppercase tracking-wide">Memory Usage</CardTitle>
                        </CardHeader>
                        <CardContent>
                             <div class="text-2xl font-bold">450MB</div>
                             <p class="text-xs text-slate-500 mt-1">of 2GB Limit</p>
                        </CardContent>
                    </Card>
                    <Card>
                         <CardHeader class="pb-2">
                            <CardTitle class="text-sm font-medium text-slate-500 uppercase tracking-wide">Network</CardTitle>
                        </CardHeader>
                        <CardContent>
                             <div class="text-2xl font-bold">1.2GB</div>
                             <p class="text-xs text-slate-500 mt-1">Transfer this month</p>
                        </CardContent>
                    </Card>
                </div>

                <div class="grid grid-cols-1 md:grid-cols-2 gap-6">
                    <Card>
                        <CardHeader>
                            <CardTitle>Instance Actions</CardTitle>
                            <CardDescription>Manage the running state of your application.</CardDescription>
                        </CardHeader>
                        <CardContent class="grid grid-cols-2 gap-4">
                            <Button @click="triggerDeployment" variant="outline" class="h-auto py-4 flex flex-col gap-2 hover:bg-blue-50 hover:text-blue-600 hover:border-blue-200 dark:hover:bg-blue-900/10">
                                <RefreshCw class="w-6 h-6" />
                                <span>Redeploy</span>
                            </Button>
                            <Button @click="stopProject" variant="outline" class="h-auto py-4 flex flex-col gap-2 hover:bg-red-50 hover:text-red-600 hover:border-red-200 dark:hover:bg-red-900/10">
                                <Square class="w-6 h-6 fill-current" />
                                <span>Stop</span>
                            </Button>
                        </CardContent>
                    </Card>

                    <Card>
                        <CardHeader>
                            <CardTitle>Latest Activity</CardTitle>
                            <CardDescription>Recent events and deployments.</CardDescription>
                        </CardHeader>
                        <CardContent>
                            <div class="space-y-4">
                                <div class="flex gap-3 text-sm">
                                    <div class="w-2 h-2 mt-1.5 rounded-full bg-green-500"></div>
                                    <div>
                                        <p class="font-medium">Deployment Successful</p>
                                        <p class="text-slate-500 text-xs">2 minutes ago</p>
                                    </div>
                                </div>
                                <div class="flex gap-3 text-sm">
                                    <div class="w-2 h-2 mt-1.5 rounded-full bg-blue-500"></div>
                                    <div>
                                        <p class="font-medium">Configuration Updated</p>
                                        <p class="text-slate-500 text-xs">1 hour ago</p>
                                    </div>
                                </div>
                            </div>
                        </CardContent>
                    </Card>
                </div>
            </div>

            <!-- TAB: ENVIRONMENT -->
            <div v-else-if="activeTab === 'env'" class="space-y-6 animate-in fade-in slide-in-from-bottom-2 duration-300">
                <Card>
                    <CardHeader>
                        <CardTitle>Environment Variables</CardTitle>
                        <CardDescription>Manage your .env file. Secrets are encrypted at rest.</CardDescription>
                    </CardHeader>
                    <CardContent class="space-y-4">
                        <div class="bg-black rounded-lg p-1">
                             <textarea
                                class="w-full h-[400px] bg-zinc-900 text-white font-mono text-sm p-4 rounded focus:outline-none resize-none"
                                placeholder="APP_KEY=base64:..."
                                spellcheck="false"
                             >
APP_NAME=LetsDeployApp
APP_ENV=production
APP_DEBUG=false
DB_CONNECTION=pgsql
                             </textarea>
                        </div>
                    </CardContent>
                    <CardFooter class="flex justify-between border-t p-6">
                        <Button variant="outline">
                            <Upload class="w-4 h-4 mr-2" /> Upload .env file
                        </Button>
                        <Button>
                            <Save class="w-4 h-4 mr-2" /> Save Changes
                        </Button>
                    </CardFooter>
                </Card>
            </div>

            <!-- TAB: DATABASE -->
            <div v-else-if="activeTab === 'database'" class="space-y-6 animate-in fade-in slide-in-from-bottom-2 duration-300">
                <Card>
                    <CardHeader>
                        <div class="flex items-center gap-2">
                             <Database class="w-5 h-5 text-blue-600" />
                            <CardTitle>Database Management</CardTitle>
                        </div>
                        <CardDescription>Direct connection details for your managed database.</CardDescription>
                    </CardHeader>
                    <CardContent class="space-y-4">
                        <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                            <div class="space-y-1">
                                <Label>Host</Label>
                                <div class="bg-slate-100 dark:bg-zinc-800 p-2 rounded border font-mono text-sm flex justify-between items-center group">
                                    <span>db-{{ project.subdomain }}.letsdeploy.app</span>
                                </div>
                            </div>
                            <div class="space-y-1">
                                <Label>Port</Label>
                                <div class="bg-slate-100 dark:bg-zinc-800 p-2 rounded border font-mono text-sm">
                                    5432
                                </div>
                            </div>
                             <div class="space-y-1">
                                <Label>Username</Label>
                                <div class="bg-slate-100 dark:bg-zinc-800 p-2 rounded border font-mono text-sm">
                                    user_{{ project.id }}
                                </div>
                            </div>
                             <div class="space-y-1">
                                <Label>Database Name</Label>
                                <div class="bg-slate-100 dark:bg-zinc-800 p-2 rounded border font-mono text-sm">
                                    db_{{ project.id }}
                                </div>
                            </div>
                        </div>
                        <div class="pt-4">
                            <Button variant="outline" class="w-full">
                                Reset Database Password
                            </Button>
                        </div>
                    </CardContent>
                </Card>
            </div>

            <!-- TAB: SETTINGS -->
            <div v-else-if="activeTab === 'settings'" class="space-y-6 animate-in fade-in slide-in-from-bottom-2 duration-300">
                <Card>
                    <CardHeader>
                        <CardTitle>General Settings</CardTitle>
                    </CardHeader>
                    <CardContent class="space-y-4">
                        <div class="grid gap-2">
                            <Label>Project Name</Label>
                            <Input :model-value="project.name" disabled />
                        </div>
                    </CardContent>
                </Card>

                <Card class="border-red-200 dark:border-red-900/50 bg-red-50/50 dark:bg-red-900/10">
                    <CardHeader>
                        <div class="flex items-center gap-2 text-red-600">
                            <ShieldAlert class="w-5 h-5" />
                            <CardTitle>Danger Zone</CardTitle>
                        </div>
                    </CardHeader>
                    <CardContent>
                        <div class="flex items-center justify-between">
                            <div>
                                <p class="font-bold text-slate-900 dark:text-white">Delete Project</p>
                                <p class="text-sm text-slate-500">Permanently remove this project and all its data.</p>
                            </div>
                            <Button @click="deleteProject" variant="destructive" :disabled="!isOwner" :title="!isOwner ? 'Only Owner can delete' : ''">
                                <Trash2 class="w-4 h-4 mr-2" />
                                Delete Project
                            </Button>
                        </div>
                    </CardContent>
                </Card>
            </div>
        </div>
    </AppLayout>
</template>
