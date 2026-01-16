<script setup lang="ts">
import { Head, useForm } from '@inertiajs/vue3';
import { ref } from 'vue';

import AuthLayout from '@/layouts/AuthLayout.vue';
import InputError from '@/components/InputError.vue';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Spinner } from '@/components/ui/spinner';
import { login, register } from '@/routes';
import { request } from '@/routes/password';

defineProps<{
    status?: string;
    canResetPassword: boolean;
    canRegister: boolean;
}>();

// Owl State
const owlMood = ref<'neutral' | 'happy' | 'thinking' | 'sorry'>('neutral');
const owlMessage = ref("Welcome back!");

const form = useForm({
    email: '',
    password: '',
    remember: false,
});

const submit = () => {
    owlMood.value = 'thinking';
    owlMessage.value = "Checking credentials...";
    
    form.post(login.url(), {
        onFinish: () => {
            form.reset('password');
            owlMood.value = 'neutral';
        },
        onError: () => {
            owlMood.value = 'sorry';
            owlMessage.value = "Hmm, that didn't work. Try again?";
        }
    });
};

const onEmailFocus = () => { owlMood.value = 'happy'; owlMessage.value = "Good to see you again!"; };
const onPasswordFocus = () => { owlMood.value = 'sorry'; owlMessage.value = "Hush hush."; };

</script>

<template>
    <AuthLayout 
        :mood="owlMood" 
        title="Welcome Back" 
        subtitle="Ready to deploy something updates?"
    >
        <template #owlMessage>{{ owlMessage }}</template>

        <template #header>Log in</template>
        <template #subHeader>
            Don't have an account? 
            <a :href="register.url()" class="font-medium text-blue-600 hover:text-blue-500">Sign up</a>
        </template>

        <Head title="Log in" />

        <div v-if="status" class="mb-4 text-center text-sm font-medium text-green-600">
            {{ status }}
        </div>

        <form @submit.prevent="submit" class="space-y-6">
            <div class="space-y-4">
                <div class="grid gap-2">
                    <Label for="email">Email</Label>
                    <Input id="email" v-model="form.email" type="email" required autofocus @focus="onEmailFocus" placeholder="email@example.com" />
                    <InputError :message="form.errors.email" />
                </div>

                <div class="grid gap-2">
                    <div class="flex items-center justify-between">
                        <Label for="password">Password</Label>
                        <a v-if="canResetPassword" :href="request.url()" class="text-sm text-blue-600 hover:text-blue-500">
                            Forgot password?
                        </a>
                    </div>
                    <Input id="password" v-model="form.password" type="password" required @focus="onPasswordFocus" placeholder="••••••••" />
                    <InputError :message="form.errors.password" />
                </div>

                <div class="flex items-center space-x-2">
                    <Checkbox id="remember" v-model:checked="form.remember" />
                    <Label for="remember" class="text-sm font-normal text-slate-600 dark:text-slate-400">Remember me</Label>
                </div>
            </div>

            <Button type="submit" class="w-full h-12 text-lg bg-blue-600 hover:bg-blue-700" :disabled="form.processing">
                <Spinner v-if="form.processing" class="mr-2" />
                Log in
            </Button>
        </form>

    </AuthLayout>
</template>
