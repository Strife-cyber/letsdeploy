<script setup lang="ts">
import { ref, computed } from 'vue';
import { useForm } from '@inertiajs/vue3';
import { Dialog, DialogContent, DialogHeader, DialogTitle, DialogDescription, DialogFooter } from '@/components/ui/dialog';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Loader2, Terminal, CheckCircle2, Server, Database, Code2 } from 'lucide-vue-next';
import OwlAvatar from '@/components/OwlAvatar.vue';



const props = defineProps<{
    open: boolean;
}>();

const emit = defineEmits(['update:open', 'created']);

const step = ref(1);
const isDeploying = ref(false);
const deploymentLogs = ref<string[]>([]);
const category = ref<'frontend' | 'backend' | null>(null);

const form = useForm({
    name: '',
    repository_url: '',
    branch: 'main',
    type: '' as 'frontend' | 'backend',
    stack: '',
    database_type: null as string | null,
});

// Step 1: Repo
// Step 2: Category (Frontend/Backend)
// Step 3: Stack (Filtered)
// Step 4: Database
// Step 5: Deploy

const stacks = [
    // Backend
    { id: 'laravel', name: 'Laravel', type: 'backend', icon: 'https://laravel.com/img/logomark.min.svg' },
    { id: 'express', name: 'Express', type: 'backend', icon: 'https://upload.wikimedia.org/wikipedia/commons/6/64/Expressjs.png' },
    { id: 'fast-api', name: 'FastAPI', type: 'backend', icon: 'https://fastapi.tiangolo.com/img/logo-margin/logo-teal.png' },
    { id: 'flask', name: 'Flask', type: 'backend', icon: 'https://upload.wikimedia.org/wikipedia/commons/3/3c/Flask_logo.svg' },
    { id: 'nest-js', name: 'NestJS', type: 'backend', icon: 'https://upload.wikimedia.org/wikipedia/commons/a/a8/NestJS.svg' },
    { id: 'django', name: 'Django', type: 'backend', icon: 'https://upload.wikimedia.org/wikipedia/commons/7/75/Django_logo.svg' },
    
    // Frontend
    { id: 'react', name: 'React', type: 'frontend', icon: 'https://upload.wikimedia.org/wikipedia/commons/a/a7/React-icon.svg' },
    { id: 'vue', name: 'Vue.js', type: 'frontend', icon: 'https://upload.wikimedia.org/wikipedia/commons/9/95/Vue.js_Logo_2.svg' },
    { id: 'angular', name: 'Angular', type: 'frontend', icon: 'https://angular.io/assets/images/logos/angular/angular.svg' },
    { id: 'svelte', name: 'Svelte', type: 'frontend', icon: 'https://upload.wikimedia.org/wikipedia/commons/1/1b/Svelte_Logo.svg' },
    { id: 'next-js', name: 'Next.js', type: 'frontend', icon: 'https://assets.vercel.com/image/upload/v1662130559/nextjs/Icon_light_background.png' },
    { id: 'nuxt-js', name: 'Nuxt.js', type: 'frontend', icon: 'https://upload.wikimedia.org/wikipedia/commons/a/ae/Nuxt_logo.svg' },
    { id: 'html-css-js', name: 'Static HTML', type: 'frontend', icon: 'https://upload.wikimedia.org/wikipedia/commons/6/61/HTML5_logo_and_wordmark.svg' },
];

const filteredStacks = computed(() => {
    return stacks.filter(s => s.type === category.value);
});

// ... databases definition ...
const databases = [
    { id: null, name: 'None', icon: Server },
    { id: 'mysql', name: 'MySQL', icon: Database },
    { id: 'postgresql', name: 'PostgreSQL', icon: Database },
];

const nextStep = () => {
    if (step.value < 5) step.value++;
};

const prevStep = () => {
    if (step.value > 1) step.value--;
};

const startDeployment = () => {
    step.value = 5;
    isDeploying.value = true;
    deploymentLogs.value = ["Initializing deployment environment..."];

    // Update form values based on selection
    form.type = category.value as 'frontend' | 'backend';
    // Stack is already bound to form.stack (need to update template)
    
    // Simulate deployment steps visually
    const sequence = [
        { msg: `Cloning repository ${form.repository_url}...`, delay: 800 },
        { msg: "Checking out branch 'main'...", delay: 1500 },
        { msg: `Detecting stack... Found ${stacks.find(s => s.id === form.stack)?.name || 'Unknown'}`, delay: 2200 },
        { msg: "Installing dependencies...", delay: 3000 },
        { msg: "Building assets...", delay: 4500 },
        { msg: "Provisioning database...", delay: 6000 },
        { msg: "Generating SSL certificates...", delay: 7000 },
        { msg: "Deploying to edge network...", delay: 8000 },
        { msg: "Sending to mission control...", delay: 9000 },
    ];

    let i = 0;
    const interval = setInterval(() => {
        if (i >= sequence.length) {
            clearInterval(interval);
            
            // Post to backend
            form.post('/projects', {
                onSuccess: () => {
                    isDeploying.value = false;
                    deploymentLogs.value.push("🚀 Deployment Successful!");
                    
                    setTimeout(() => {
                        emit('created', form.data()); // Just to notify parent, though Inertia handles reload
                        emit('update:open', false);
                        step.value = 1;
                        form.reset();
                        deploymentLogs.value = [];
                        category.value = null;
                    }, 1000);
                },
                onError: (errors) => {
                     isDeploying.value = false;
                     deploymentLogs.value.push("❌ Deployment Failed: " + Object.values(errors).join(', '));
                }
            });
            return;
        }
        
        const currentStep = sequence[i];
        setTimeout(() => {
             if (deploymentLogs.value) deploymentLogs.value.push(currentStep.msg);
        }, Math.random() * 500);
        
        i++;
    }, 1000);
};

const owlMood = computed(() => {
    if (step.value === 1) return 'happy';
    if (step.value === 2) return 'thinking';
    if (step.value === 3) return 'thinking';
    if (step.value === 4) return 'neutral';
    if (step.value === 5) return 'excited';
    return 'neutral';
});

const owlMessage = computed(() => {
    if (step.value === 1) return "Let's connect your code!";
    if (step.value === 2) return "What kind of project is this?";
    if (step.value === 3) return "Which framework are you using?";
    if (step.value === 4) return "Need a place to store data?";
    if (step.value === 5) return "Here we go! Blast off!";
    return "";
});
</script>

<template>
    <Dialog :open="open" @update:open="$emit('update:open', $event)">
        <DialogContent class="sm:max-w-2xl">
            <DialogHeader class="flex flex-row items-center gap-4">
               <div class="hidden sm:block">
                    <OwlAvatar :mood="owlMood" className="w-16 h-16" />
               </div>
               <div>
                   <DialogTitle>Create New Project</DialogTitle>
                   <DialogDescription>
                       {{ owlMessage }}
                   </DialogDescription>
               </div>
            </DialogHeader>

            <div class="py-4 min-h-[300px]">
                <!-- Step 1: Repo -->
                <div v-if="step === 1" class="space-y-4 animate-in fade-in slide-in-from-right-4">
                    <div class="grid gap-2">
                        <Label>Project Name</Label>
                        <Input v-model="form.name" placeholder="my-awesome-app" autofocus />
                    </div>
                    <div class="grid gap-2">
                        <Label>GitHub Repository URL</Label>
                        <Input v-model="form.repository_url" placeholder="https://github.com/user/repo" />
                    </div>
                </div>

                <!-- Step 2: Category -->
                <div v-if="step === 2" class="animate-in fade-in slide-in-from-right-4">
                    <Label class="mb-4 block">Project Type</Label>
                    <div class="grid grid-cols-2 gap-4">
                        <div 
                            @click="category = 'frontend'; nextStep()"
                            class="cursor-pointer border-2 rounded-xl p-6 flex flex-col items-center gap-4 hover:border-blue-500 transition-all hover:bg-slate-50 dark:hover:bg-zinc-900"
                            :class="category === 'frontend' ? 'border-blue-600 bg-blue-50' : 'border-slate-200 dark:border-zinc-800'"
                        >
                            <div class="w-16 h-16 rounded-full bg-pink-100 flex items-center justify-center text-pink-500">
                                <Code2 class="w-8 h-8" />
                            </div>
                            <span class="font-bold text-lg">Frontend</span>
                            <span class="text-xs text-center text-slate-500">React, Vue, Static Sites...</span>
                        </div>

                        <div 
                             @click="category = 'backend'; nextStep()"
                            class="cursor-pointer border-2 rounded-xl p-6 flex flex-col items-center gap-4 hover:border-blue-500 transition-all hover:bg-slate-50 dark:hover:bg-zinc-900"
                             :class="category === 'backend' ? 'border-blue-600 bg-blue-50' : 'border-slate-200 dark:border-zinc-800'"
                        >
                             <div class="w-16 h-16 rounded-full bg-indigo-100 flex items-center justify-center text-indigo-500">
                                <Server class="w-8 h-8" />
                            </div>
                            <span class="font-bold text-lg">Backend</span>
                            <span class="text-xs text-center text-slate-500">Laravel, Node, Python...</span>
                        </div>
                    </div>
                </div>

                 <!-- Step 3: Stack -->
                <div v-if="step === 3" class="animate-in fade-in slide-in-from-right-4">
                    <Label class="mb-4 block">Select Technology</Label>
                    <div class="grid grid-cols-3 gap-4 max-h-[300px] overflow-y-auto p-1">
                        <div 
                            v-for="stack in filteredStacks" :key="stack.id"
                            @click="form.stack = stack.id"
                            class="cursor-pointer border-2 rounded-xl p-4 flex flex-col items-center gap-2 hover:border-blue-500 transition-all text-center"
                            :class="form.stack === stack.id ? 'border-blue-600 bg-blue-50 dark:bg-blue-900/20' : 'border-slate-200 dark:border-zinc-800'"
                        >
                            <img :src="stack.icon" class="w-10 h-10 object-contain" />
                            <span class="font-medium text-sm">{{ stack.name }}</span>
                        </div>
                    </div>
                </div>

                <!-- Step 4: Database -->
                <div v-if="step === 4" class="animate-in fade-in slide-in-from-right-4">
                    <Label class="mb-4 block">Provision Database</Label>
                     <div class="grid grid-cols-1 gap-4">
                        <div 
                            v-for="db in databases" :key="db.id"
                            @click="form.database_type = db.id"
                            class="cursor-pointer border-2 rounded-xl p-4 flex items-center gap-4 hover:border-blue-500 transition-all"
                             :class="form.database_type === db.id ? 'border-blue-600 bg-blue-50 dark:bg-blue-900/20' : 'border-slate-200 dark:border-zinc-800'"
                        >
                            <div class="w-10 h-10 rounded-full bg-slate-100 dark:bg-zinc-800 flex items-center justify-center">
                                <component :is="db.icon" class="w-5 h-5" />
                            </div>
                            <span class="font-medium text-lg">{{ db.name }}</span>
                        </div>
                    </div>
                </div>

                <!-- Step 5: Terminal -->
                <div v-if="step === 5" class="h-[300px] w-full bg-slate-950 rounded-lg p-4 font-mono text-sm overflow-y-auto text-green-400 border border-slate-800 shadow-inner">
                    <div v-for="(log, i) in deploymentLogs" :key="i" class="mb-1">
                        <span class="opacity-50 select-none mr-2">$</span>{{ log }}
                    </div>
                    <div v-if="isDeploying" class="animate-pulse">_</div>
                </div>
            </div>

            <DialogFooter class="flex justify-between sm:justify-between items-center w-full">
                <div class="flex gap-2">
                    <div v-for="i in 4" :key="i" class="w-2 h-2 rounded-full transition-colors" :class="step >= i ? 'bg-blue-600' : 'bg-slate-200 dark:bg-zinc-800'"></div>
                </div>

                <div class="flex gap-2">
                     <Button v-if="step > 1 && step < 5" variant="outline" @click="prevStep">Back</Button>
                     
                     <Button v-if="step === 1" @click="nextStep" :disabled="!form.name || !form.repository_url">Next</Button>
                     <Button v-if="step === 3" @click="nextStep" :disabled="!form.stack">Next</Button>
                     <Button v-if="step === 4" @click="startDeployment" class="bg-blue-600 hover:bg-blue-700">Deploy</Button>
                     <Button v-if="step === 5 && !isDeploying" disabled>Done</Button>
                </div>
            </DialogFooter>
        </DialogContent>
    </Dialog>
</template>
