<script setup lang="ts">
import { ref, computed } from 'vue';
import { Head, useForm, usePage } from '@inertiajs/vue3';
import AppLayout from '@/layouts/AppLayout.vue';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Card, CardContent, CardHeader, CardTitle, CardDescription } from '@/components/ui/card';
import { Upload, Smartphone, CreditCard, Loader2 } from 'lucide-vue-next';
import OwlAvatar from '@/components/OwlAvatar.vue';
import payments from '@/routes/payments';

const page = usePage();
const plan = computed(() => page.props.plan as any);
const user = computed(() => page.props.auth.user as any);

const form = useForm({
    amount: plan.value?.price || '5000',
    payment_method: '',
    transaction_id: '',
    proof_of_payment: null as File | null,
});

const previewUrl = ref<string | null>(null);

const providers = [
    {
        id: 'orange_money',
        name: 'Orange Money',
        color: 'bg-orange-500',
        number: '+237 69X XXX XXX',
        code: '#150#',
        logo: 'https://upload.wikimedia.org/wikipedia/commons/thumb/c/c8/Orange_logo.svg/1200px-Orange_logo.svg.png'
    },
    {
        id: 'momo',
        name: 'MTN MoMo',
        color: 'bg-yellow-400',
        number: '+237 67X XXX XXX',
        code: '*126#',
        logo: 'https://upload.wikimedia.org/wikipedia/commons/thumb/9/93/New-mtn-logo.jpg/800px-New-mtn-logo.jpg'
    },
];

const selectedProvider = computed(() => providers.find(p => p.id === form.payment_method));

const handleFileChange = (event: Event) => {
    const input = event.target as HTMLInputElement;
    if (input.files && input.files[0]) {
        form.proof_of_payment = input.files[0];
        previewUrl.value = URL.createObjectURL(input.files[0]);
    }
};

const submit = () => {
    form.post(payments.store.url(), {
        preserveScroll: true,
        forceFormData: true, 
    });
};

const owlMessage = computed(() => {
    return `Hey ${user.value.name}, you have a 1 week deadline to pay for your ${plan.value?.name ?? 'Standard'} plan, otherwise all your projects will go down! 😱`;
});
</script>

<template>
    <Head title="Make Payment" />

    <AppLayout :breadcrumbs="[{ title: 'Payments', href: '#' }, { title: 'New', href: '#' }]">
        <div class="mx-auto p-4 md:p-8 space-y-8">
            <!-- Owl Notification -->
            <div class="bg-red-50 dark:bg-red-900/10 border-l-4 border-red-500 p-6 rounded-r-xl flex items-start gap-6 shadow-sm">
                <div class="shrink-0">
                    <OwlAvatar mood="scared" className="w-16 h-16" />
                </div>
                <div>
                    <h3 class="font-bold text-red-700 dark:text-red-400 text-lg mb-1">Urgent Reminder!</h3>
                    <p class="text-red-600 dark:text-red-300">{{ owlMessage }}</p>
                </div>
            </div>

            <div class="text-center space-y-2">
                <h1 class="text-3xl font-bold tracking-tight">Fund your Plan</h1>
                <p class="text-slate-500">Securely pay via mobile money to keep your account active.</p>
            </div>

            <div class="grid grid-cols-1 md:grid-cols-2 gap-8">
                <!-- LEFT: Payment Form -->
                <div class="space-y-6">
                    <!-- Step 1: Details -->
                    <Card>
                        <CardHeader>
                            <CardTitle>1. Plan Details</CardTitle>
                        </CardHeader>
                        <CardContent class="space-y-4">
                            <div class="bg-slate-100 dark:bg-zinc-800 p-4 rounded-lg flex justify-between items-center">
                                <div>
                                    <p class="text-xs text-slate-500 uppercase tracking-widest">Current Plan</p>
                                    <p class="font-bold text-lg">{{ plan?.name }}</p>
                                </div>
                                <div class="text-right">
                                    <p class="text-xs text-slate-500 uppercase tracking-widest">Price</p>
                                    <p class="font-bold text-lg">{{ plan?.price }} XAF</p>
                                </div>
                            </div>

                            <div class="grid gap-2">
                                <Label>Amount to Pay (XAF)</Label>
                                <div class="relative">
                                    <span class="absolute left-3 top-2.5 text-slate-500 font-bold">₣</span>
                                    <Input v-model="form.amount" type="number" class="pl-8" />
                                </div>
                            </div>
                        </CardContent>
                    </Card>

                    <!-- Step 2: Provider -->
                    <Card>
                        <CardHeader>
                            <CardTitle>2. Payment Method</CardTitle>
                        </CardHeader>
                        <CardContent class="grid grid-cols-2 gap-4">
                            <div
                                v-for="p in providers" :key="p.id"
                                @click="form.payment_method = p.id"
                                class="cursor-pointer border-2 rounded-xl p-4 flex flex-col items-center gap-2 transition-all hover:scale-105"
                                :class="form.payment_method === p.id ? 'border-blue-500 bg-blue-50 dark:bg-blue-900/10' : 'border-slate-200 dark:border-zinc-800'"
                            >
                                <div class="w-12 h-12 rounded-full overflow-hidden flex items-center justify-center bg-white shadow-sm p-1">
                                    <img :src="p.logo" class="object-contain w-full h-full" />
                                </div>
                                <span class="font-bold text-sm">{{ p.name }}</span>
                            </div>
                        </CardContent>
                    </Card>

                    <!-- Step 3: Proof -->
                    <Card>
                        <CardHeader>
                            <CardTitle>3. Verification</CardTitle>
                        </CardHeader>
                        <CardContent class="space-y-4">
                             <div class="grid gap-2">
                                <Label>Transaction ID / Reference</Label>
                                <Input v-model="form.transaction_id" placeholder="e.g. CI2401..." />
                            </div>

                            <div class="grid gap-2">
                                <Label>Upload Screenshot</Label>
                                <div class="border-2 border-dashed border-slate-200 dark:border-zinc-800 rounded-xl p-8 text-center hover:bg-slate-50 dark:hover:bg-zinc-900/50 transition-colors relative">
                                    <input type="file" @change="handleFileChange" accept="image/*" class="absolute inset-0 opacity-0 cursor-pointer" />
                                    <div v-if="previewUrl" class="absolute inset-0 p-2">
                                        <img :src="previewUrl" class="w-full h-full object-contain rounded-lg" />
                                        <div class="absolute inset-0 bg-black/40 flex items-center justify-center opacity-0 hover:opacity-100 transition-opacity text-white font-medium rounded-lg">
                                            Change Image
                                        </div>
                                    </div>
                                    <div v-else class="flex flex-col items-center gap-2 text-slate-500">
                                        <Upload class="w-8 h-8" />
                                        <span class="text-sm">Click to upload proof</span>
                                    </div>
                                </div>
                            </div>
                        </CardContent>
                    </Card>

                    <Button @click="submit" class="w-full bg-blue-600 hover:bg-blue-700 text-lg py-6" :disabled="form.processing">
                        <Loader2 v-if="form.processing" class="w-5 h-5 mr-2 animate-spin" />
                        Submit Payment
                    </Button>
                </div>

                <!-- RIGHT: Instructions Panel -->
                <div class="space-y-6">
                    <div v-if="selectedProvider" class="bg-slate-950 text-white rounded-3xl p-8 shadow-2xl relative overflow-hidden animate-in fade-in slide-in-from-right-8">
                        <!-- Decor -->
                        <div class="absolute -right-10 -top-10 w-40 h-40 rounded-full opacity-20" :class="selectedProvider.color"></div>
                        <div class="absolute -left-10 -bottom-10 w-40 h-40 rounded-full opacity-20" :class="selectedProvider.color"></div>

                        <div class="relative z-10 space-y-6">
                            <div class="flex items-center gap-4">
                                <div class="w-16 h-16 rounded-2xl bg-white p-2 flex items-center justify-center">
                                     <img :src="selectedProvider.logo" class="object-contain w-full h-full" />
                                </div>
                                <div>
                                    <h3 class="text-2xl font-bold">{{ selectedProvider.name }}</h3>
                                    <span class="opacity-75">Merchant Payment</span>
                                </div>
                            </div>

                            <hr class="border-white/10" />

                            <div class="space-y-4">
                                <div>
                                    <span class="text-xs uppercase tracking-wider opacity-50 block mb-1">Merchant Number</span>
                                    <p class="text-3xl font-mono font-bold">{{ selectedProvider.number }}</p>
                                </div>
                                <div class="flex items-center justify-between">
                                    <div>
                                         <span class="text-xs uppercase tracking-wider opacity-50 block mb-1">USSD Code</span>
                                        <p class="text-xl font-mono">{{ selectedProvider.code }}</p>
                                    </div>
                                    <div>
                                         <span class="text-xs uppercase tracking-wider opacity-50 block mb-1">Fee</span>
                                        <p class="text-xl font-mono">0 XAF</p>
                                    </div>
                                </div>
                            </div>

                            <div class="bg-white/10 rounded-xl p-4 flex gap-3 items-start">
                                <Smartphone class="w-5 h-5 mt-0.5 shrink-0" />
                                <div class="text-sm opacity-90">
                                    <p class="font-bold mb-1">How to pay:</p>
                                    <ol class="list-decimal list-inside space-y-1">
                                        <li>Dial <strong>{{ selectedProvider.code }}</strong></li>
                                        <li>Select <strong>Pay Merchant</strong></li>
                                        <li>Enter Number: <strong>{{ selectedProvider.number }}</strong></li>
                                        <li>Enter Amount: <strong>{{ form.amount }}</strong></li>
                                        <li>Confirm with PIN</li>
                                        <li>Enter the generic Reference ID below</li>
                                    </ol>
                                </div>
                            </div>
                        </div>
                    </div>

                    <!-- Idle State -->
                    <div v-else class="h-full flex flex-col items-center justify-center text-center p-8 border-2 border-dashed border-slate-200 dark:border-zinc-800 rounded-3xl opacity-50">
                        <CreditCard class="w-16 h-16 mb-4" />
                        <h3 class="font-bold text-xl">Select a Provider</h3>
                        <p>Choose a payment method on the left to see payment details.</p>
                    </div>
                </div>
            </div>
        </div>
    </AppLayout>
</template>
