<script setup lang="ts">
import { Head, useForm } from '@inertiajs/vue3';
import { ref, onMounted, computed } from 'vue';
import { Check, ArrowRight, ArrowLeft, Loader2 } from 'lucide-vue-next';

import AuthLayout from '@/layouts/AuthLayout.vue';
import InputError from '@/components/InputError.vue';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { login, register } from '@/routes';
import type { Plan } from '@/types';

const props = defineProps<{
    plans: Plan[];
}>();

// Wizard State
const step = ref(1);
const totalSteps = 2; // 1: Plan, 2: Details

// Owl State
const owlMood = ref<'neutral' | 'happy' | 'thinking' | 'sorry' | 'excited' | 'surprised'>('neutral');
const owlMessage = ref("First things first!");
const isThinking = ref(false);

const form = useForm({
    name: '',
    email: '',
    password: '',
    password_confirmation: '',
    plan_id: null as null | number,
});

// Watch Name for personal greeting
import { watch } from 'vue';
watch(() => form.name, (newName) => {
    if (newName.length > 2) {
        owlMood.value = 'happy';
        owlMessage.value = `Nice to meet you, ${newName.split(' ')[0]}!`;
    } else {
        owlMood.value = 'neutral';
        owlMessage.value = "I'm listening...";
    }
});

watch(() => form.email, (newEmail) => {
    if (newEmail.includes('@') && newEmail.includes('.')) {
        owlMood.value = 'excited';
        owlMessage.value = `A valid email! I'll send your confirmation there.`;
    } else if (newEmail.length > 5) {
         owlMood.value = 'thinking';
         owlMessage.value = "Typing an email... don't forget the @ symbol!";
    }
});


onMounted(() => {
    const params = new URLSearchParams(window.location.search);
    const planParam = params.get('plan');
    if (planParam) {
        const selectedPlan = props.plans.find(p => p.id.toString() === planParam);
        if (selectedPlan) {
            form.plan_id = selectedPlan.id;
            step.value = 2; // Jump to account details
            owlMood.value = 'happy';
            owlMessage.value = `Excellent choice: ${selectedPlan.name}.`;
        }
    }
});

// Step Navigation
const selectPlan = (planId: number | null) => {
    form.plan_id = planId;
    if (planId) {
        owlMood.value = 'happy';
        owlMessage.value = "Great pick! Now, who are you?";
    } else {
        owlMood.value = 'neutral';
        owlMessage.value = "No worries, you can pick one later.";
    }
    // Smooth delay for effect
    setTimeout(() => {
        step.value = 2;
    }, 300);
};

const goBack = () => {
    step.value = 1;
    owlMood.value = 'thinking';
    owlMessage.value = "Changing your mind? No problem.";
};

const submit = () => {
    isThinking.value = true;
    owlMood.value = 'thinking';
    owlMessage.value = "Creating your universe...";
    
    form.post(register.url(), {
        onFinish: () => {
            isThinking.value = false;
            form.reset('password', 'password_confirmation');
            owlMood.value = 'neutral';
        },
        onError: () => {
             isThinking.value = false;
             owlMood.value = 'sorry';
             owlMessage.value = "Something's not right. Check the red fields.";
        }
    });
};

// Focus Handlers
const onNameFocus = () => { owlMood.value = 'neutral'; owlMessage.value = "What should I call you?"; };
const onPasswordFocus = () => { owlMood.value = 'surprised'; owlMessage.value = "Oooh, a secret! Don't worry, I'm not looking."; };
const onEmailFocus = () => { owlMood.value = 'happy'; owlMessage.value = "I need an email to send your invite URL to!"; };

// Computed for Plan Display
const selectedPlanName = computed(() => {
    return props.plans.find(p => p.id === form.plan_id)?.name || 'Unknown Plan';
});
</script>

<template>
    <AuthLayout 
        :mood="owlMood" 
        :title="step === 1 ? 'Choose Your Path' : 'Identity Verification'" 
        :subtitle="step === 1 ? 'Select the resources you need to lift off.' : 'Almost ready for takeoff.'"
    >
        <template #owlMessage>{{ owlMessage }}</template>

        <template #header>
            <span v-if="step === 1">Select a Plan</span>
            <span v-else>Create Account</span>
        </template>
        <template #subHeader>
            <span v-if="step === 1">
                Already have an account? <a :href="login.url()" class="font-medium text-blue-600 hover:text-blue-500">Log in</a>
            </span>
            <span v-else>
                Setting up <strong>{{ selectedPlanName }}</strong>. <button @click="goBack" class="text-blue-600 hover:underline">Change?</button>
            </span>
        </template>

        <Head title="Register" />

        <!-- Transition Wrapper could be added here for animations -->
        <div class="relative w-full overflow-hidden min-h-[400px]">
            
            <!-- Step 1: Plan Selection -->
            <transition 
                enter-active-class="transition duration-300 ease-out" 
                enter-from-class="transform translate-x-full opacity-0" 
                enter-to-class="transform translate-x-0 opacity-100"
                leave-active-class="transition duration-200 ease-in absolute w-full top-0" 
                leave-from-class="transform translate-x-0 opacity-100" 
                leave-to-class="transform -translate-x-full opacity-0"
            >
                <div v-if="step === 1" class="space-y-4 pt-2">
                    <div 
                        v-for="plan in plans" 
                        :key="plan.id"
                        @click="selectPlan(plan.id)"
                        class="group relative flex items-center justify-between p-5 rounded-2xl border-2 cursor-pointer transition-all duration-300 hover:shadow-md bg-white dark:bg-zinc-900"
                        :class="form.plan_id === plan.id ? 'border-blue-500 ring-2 ring-blue-500/20' : 'border-slate-200 dark:border-zinc-800 hover:border-blue-300'"
                    >
                        <div class="flex items-center gap-4">
                            <div class="w-12 h-12 rounded-xl flex items-center justify-center text-lg font-bold"
                                :class="form.plan_id === plan.id ? 'bg-blue-600 text-white' : 'bg-slate-100 dark:bg-zinc-800 text-slate-500'">
                                {{ plan.name.charAt(0) }}
                            </div>
                            <div>
                                <h3 class="font-bold text-slate-900 dark:text-white">{{ plan.name }}</h3>
                                <p class="text-sm text-slate-500">{{ plan.ram }}GB RAM • {{ plan.projects_allowed || 1 }} Projects • {{ plan.storage || 10 }}GB</p>
                            </div>
                        </div>
                        <div class="text-right">
                            <span class="block font-bold text-lg text-slate-900 dark:text-white">{{ plan.price > 0 ? `${plan.price} Francs` : 'Free' }}</span>
                            <span class="text-xs text-slate-400">/mo</span>
                        </div>
                    </div>
                    
                    <!-- Skip Option -->
                    <div class="text-center pt-4">
                         <button type="button" @click="selectPlan(null)" class="text-sm text-slate-500 hover:text-slate-800 dark:hover:text-slate-300 underline underline-offset-4 transition-colors">
                            I'll choose a plan later
                        </button>
                    </div>
                </div>
            </transition>

            <!-- Step 2: Account Form -->
            <transition 
                enter-active-class="transition duration-300 ease-out delay-100" 
                enter-from-class="transform translate-x-full opacity-0" 
                enter-to-class="transform translate-x-0 opacity-100"
                leave-active-class="transition duration-200 ease-in absolute w-full top-0" 
                leave-from-class="transform translate-x-0 opacity-100" 
                leave-to-class="transform -translate-x-full opacity-0"
            >
                <form v-if="step === 2" @submit.prevent="submit" class="space-y-5 pt-2">
                    <div class="space-y-4">
                        <div class="grid gap-2">
                            <Label for="name">Full Name</Label>
                            <Input id="name" v-model="form.name" type="text" required autofocus @focus="onNameFocus" placeholder="e.g. Jane Doe" class="h-11" />
                            <InputError :message="form.errors.name" />
                        </div>

                        <div class="grid gap-2">
                            <Label for="email">Email</Label>
                            <Input id="email" v-model="form.email" type="email" required @focus="onEmailFocus" placeholder="jane@example.com" class="h-11" />
                            <InputError :message="form.errors.email" />
                        </div>

                        <div class="grid gap-2">
                            <Label for="password">Password</Label>
                            <Input id="password" v-model="form.password" type="password" required @focus="onPasswordFocus" placeholder="••••••••" class="h-11" />
                            <InputError :message="form.errors.password" />
                        </div>

                        <div class="grid gap-2">
                            <Label for="password_confirmation">Confirm Password</Label>
                            <Input id="password_confirmation" v-model="form.password_confirmation" type="password" required @focus="onPasswordFocus" placeholder="••••••••" class="h-11" />
                        </div>
                    </div>

                    <div class="flex gap-4 pt-2">
                        <Button type="button" variant="outline" @click="goBack" class="h-12 w-12 rounded-xl p-0 flex items-center justify-center shrink-0">
                            <ArrowLeft class="w-5 h-5" />
                        </Button>
                        <Button type="submit" class="h-12 flex-1 text-lg rounded-xl bg-blue-600 hover:bg-blue-700 shadow-lg shadow-blue-500/20" :disabled="form.processing">
                            <Loader2 v-if="form.processing" class="mr-2 h-5 w-5 animate-spin" />
                            Complete Setup
                        </Button>
                    </div>
                </form>
            </transition>
        </div>
    </AuthLayout>
</template>
