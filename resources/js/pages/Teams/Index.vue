<script setup lang="ts">
import { ref } from 'vue';
import { Head, useForm } from '@inertiajs/vue3';
import AppLayout from '@/layouts/AppLayout.vue';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select';
import { Card, CardContent, CardHeader, CardTitle, CardDescription } from '@/components/ui/card';
import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar';
import { Badge } from '@/components/ui/badge';
import { UserPlus, Trash2, Shield, Eye, Edit, Users } from 'lucide-vue-next';
import teams from '@/routes/teams';
import type { Project } from '@/types';

const props = defineProps<{
    projects: Project[];
}>();

const inviteForm = useForm({
    project_id: '',
    email: '',
    role: 'viewer',
});

const inviteMember = () => {
    inviteForm.post(teams.store.url(), {
        preserveScroll: true,
        onSuccess: () => inviteForm.reset('email'),
    });
};

const removeMember = (projectId: number, userId: number) => {
    if (!confirm('Are you sure you want to remove this member?')) return;
    
    useForm({
        project_id: projectId,
        user_id: userId
    }).delete(teams.destroy.url(), {
        preserveScroll: true,
    });
};

const getRoleIcon = (role: string) => {
    switch (role) {
        case 'admin': return Shield;
        case 'editor': return Edit;
        default: return Eye;
    }
};

const getRoleBadgeVariant = (role: string) => {
    switch (role) {
        case 'admin': return 'destructive'; // Red/Orange
        case 'editor': return 'default'; // Primary color
        default: return 'secondary'; // Gray
    }
};
</script>

<template>
    <Head title="Team Management" />

    <AppLayout :breadcrumbs="[{ title: 'Teams', href: '#' }]">
        <div class="max-w-6xl mx-auto p-8 space-y-8">
            <div class="flex items-center justify-between">
                <div>
                    <h1 class="text-3xl font-bold tracking-tight">Team Management</h1>
                    <p class="text-slate-500">Manage access and roles for your projects.</p>
                </div>
            </div>

            <!-- Invite Section -->
            <Card class="bg-slate-50 dark:bg-zinc-900 border-dashed border-2">
                <CardHeader>
                    <CardTitle>Invite New Member</CardTitle>
                    <CardDescription>Add a collaborator to one of your projects.</CardDescription>
                </CardHeader>
                <CardContent>
                    <div class="flex flex-col md:flex-row gap-4 items-end">
                        <div class="grid gap-2 flex-1 w-full">
                            <Label>Project</Label>
                            <Select v-model="inviteForm.project_id">
                                <SelectTrigger>
                                    <SelectValue placeholder="Select Project" />
                                </SelectTrigger>
                                <SelectContent>
                                    <SelectItem v-for="p in projects" :key="p.id" :value="String(p.id)">
                                        {{ p.name }}
                                    </SelectItem>
                                </SelectContent>
                            </Select>
                        </div>

                        <div class="grid gap-2 flex-1 w-full">
                            <Label>Email Address</Label>
                            <Input v-model="inviteForm.email" placeholder="colleague@example.com" type="email" />
                        </div>

                        <div class="grid gap-2 w-full md:w-[150px]">
                            <Label>Role</Label>
                            <Select v-model="inviteForm.role">
                                <SelectTrigger>
                                    <SelectValue />
                                </SelectTrigger>
                                <SelectContent>
                                    <SelectItem value="viewer">Viewer</SelectItem>
                                    <SelectItem value="editor">Editor</SelectItem>
                                    <SelectItem value="admin">Admin</SelectItem>
                                </SelectContent>
                            </Select>
                        </div>

                        <Button @click="inviteMember" :disabled="inviteForm.processing" class="bg-blue-600 hover:bg-blue-700">
                             <UserPlus class="w-4 h-4 mr-2" /> Invite
                        </Button>
                    </div>
                </CardContent>
            </Card>

            <!-- Projects & Members -->
            <div class="space-y-6">
                <div v-for="project in projects" :key="project.id" class="border rounded-xl bg-white dark:bg-zinc-950 overflow-hidden shadow-sm">
                    <div class="p-6 border-b bg-slate-50/50 dark:bg-zinc-900/50 flex items-center justify-between">
                        <div class="flex items-center gap-3">
                            <div class="w-10 h-10 rounded-lg bg-blue-100 dark:bg-blue-900/20 flex items-center justify-center text-blue-600 font-bold">
                                {{ project.name.substring(0, 2).toUpperCase() }}
                            </div>
                            <div>
                                <h3 class="font-bold text-lg">{{ project.name }}</h3>
                                <p class="text-xs text-slate-500">{{ project.members.length }} Members</p>
                            </div>
                        </div>
                    </div>
                    
                    <div class="divide-y">
                        <div v-if="project.members.length === 0" class="p-8 text-center text-slate-500">
                            No other members yet. You are flying solo! 🦅
                        </div>

                        <div v-else v-for="member in project.members" :key="member.id" class="p-4 flex items-center justify-between hover:bg-slate-50 dark:hover:bg-zinc-900 transition-colors">
                            <div class="flex items-center gap-4">
                                <Avatar>
                                    <AvatarImage v-if="member.avatar" :src="member.avatar" />
                                    <AvatarFallback>{{ member.name.substring(0, 2).toUpperCase() }}</AvatarFallback>
                                </Avatar>
                                <div>
                                    <p class="font-medium">{{ member.name }}</p>
                                    <p class="text-sm text-slate-500">{{ member.email }}</p>
                                </div>
                            </div>

                            <div class="flex items-center gap-4">
                                <Badge :variant="getRoleBadgeVariant(member.role)" class="capitalize flex items-center gap-1">
                                    <component :is="getRoleIcon(member.role)" class="w-3 h-3" />
                                    {{ member.role }}
                                </Badge>
                                
                                <Button variant="ghost" size="icon" class="text-red-500 hover:text-red-700 hover:bg-red-50" @click="removeMember(project.id, member.id)">
                                    <Trash2 class="w-4 h-4" />
                                </Button>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </div>
    </AppLayout>
</template>
