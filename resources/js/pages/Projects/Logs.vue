<script setup lang="ts">
import { Head, router } from '@inertiajs/vue3';
import AppLayout from '@/layouts/AppLayout.vue';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Terminal, Clock, ArrowLeft } from 'lucide-vue-next';
import { Button } from '@/components/ui/button';
import projects from '@/routes/projects';
import type { Project } from '@/types';

const props = defineProps<{
    project: Project;
    logs: Array<{ timestamp: string; level: string; message: string }>;
}>();

const formatDate = (iso: string) => {
    return new Date(iso).toLocaleTimeString();
};

const getLevelColor = (level: string) => {
    if (level === 'ERROR') return 'text-red-500';
    if (level === 'WARN') return 'text-yellow-500';
    return 'text-blue-400';
};
</script>

<template>
    <Head :title="`${project.name} Logs`" />

    <AppLayout :breadcrumbs="[{ title: 'Projects', href: '/dashboard' }, { title: project.name, href: projects.show.url({project: project.id}) }, { title: 'Logs', href: '#' }]">
        <div class="max-w-5xl mx-auto p-4 md:p-8 space-y-6">
            <div class="flex items-center gap-4">
                <Button variant="ghost" size="icon" @click="router.visit(projects.show.url({project: project.id}))">
                    <ArrowLeft class="w-5 h-5" />
                </Button>
                <div>
                    <h1 class="text-3xl font-bold tracking-tight">Deployment Logs</h1>
                    <p class="text-slate-500">Real-time build and runtime logs.</p>
                </div>
            </div>

            <Card class="bg-black text-white font-mono border-zinc-800 shadow-2xl overflow-hidden">
                <CardHeader class="border-b border-zinc-800 bg-zinc-900/50 flex flex-row items-center justify-between py-3">
                    <div class="flex items-center gap-2">
                        <Terminal class="w-4 h-4 text-slate-400" />
                        <span class="text-sm">console_output.log</span>
                    </div>
                    <div class="flex gap-1.5">
                        <div class="w-3 h-3 rounded-full bg-red-500/20"></div>
                        <div class="w-3 h-3 rounded-full bg-yellow-500/20"></div>
                        <div class="w-3 h-3 rounded-full bg-green-500/20"></div>
                    </div>
                </CardHeader>
                <CardContent class="p-6 h-[500px] overflow-y-auto space-y-2">
                    <div v-for="(log, i) in logs" :key="i" class="flex gap-4 text-sm hover:bg-white/5 p-1 rounded transition-colors">
                        <span class="text-slate-500 shrink-0 select-none w-24">{{ formatDate(log.timestamp) }}</span>
                        <span :class="getLevelColor(log.level)" class="font-bold shrink-0 w-16">{{ log.level }}</span>
                        <span class="text-slate-300 break-all">{{ log.message }}</span>
                    </div>
                    
                    <div class="flex gap-2 items-center text-slate-500 mt-4 animate-pulse">
                        <span class="w-2 h-4 bg-slate-500 block"></span>
                    </div>
                </CardContent>
            </Card>
        </div>
    </AppLayout>
</template>
