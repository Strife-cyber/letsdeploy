<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { ref } from 'vue';

import OwlAvatar from '@/components/OwlAvatar.vue';
import { Badge } from '@/components/ui/badge';

defineProps<{
    title?: string;
    subtitle?: string;
    mood?: 'neutral' | 'happy' | 'thinking' | 'sorry';
}>();
</script>

<template>
    <div class="h-screen overflow-hidden grid grid-cols-1 lg:grid-cols-2 bg-slate-50 dark:bg-zinc-950">
        
        <!-- Left: Branding & Content (Hidden on Mobile) -->
        <div class="hidden lg:flex relative flex-col justify-between p-12 bg-blue-600 dark:bg-blue-900 text-white overflow-hidden">
             <!-- Background Patterns -->
             <div class="absolute inset-0 bg-[url('/images/grid.svg')] opacity-10"></div>
             <div class="absolute top-0 right-0 w-96 h-96 bg-blue-400 rounded-full mix-blend-multiply filter blur-3xl opacity-20 animate-blob"></div>
             <div class="absolute bottom-0 left-0 w-96 h-96 bg-indigo-400 rounded-full mix-blend-multiply filter blur-3xl opacity-20 animate-blob animation-delay-2000"></div>

             <!-- Logo -->
             <Link href="/" class="relative z-10 flex items-center gap-2 mb-12 group w-fit">
                <img src="/images/logo.svg" alt="LetsDeploy" class="w-10 h-10 drop-shadow-lg group-hover:scale-110 transition-transform" />
                <span class="text-2xl font-bold">LetsDeploy</span>
             </Link>

             <!-- Centerpiece: The Owl -->
             <div class="relative z-10 flex flex-col items-center justify-center flex-1">
                 <!-- Owl Container (Floating) -->
                 <div class="relative flex items-center justify-center p-8 transition-transform hover:scale-105 duration-500 animate-float">
                     <OwlAvatar :mood="mood || 'happy'" className="w-64 h-64 drop-shadow-2xl" />
                     
                     <!-- Chat Bubble (Comic Style) -->
                     <div v-if="$slots.owlMessage" class="absolute -top-12 -right-4 bg-white text-blue-900 border-2 border-blue-900 px-6 py-4 rounded-3xl shadow-[4px_4px_0px_0px_rgba(30,58,138,1)] z-20 max-w-[200px] transform rotate-2">
                        <p class="font-bold text-sm leading-tight text-center relative z-10">
                            <slot name="owlMessage" />
                        </p>
                        <!-- Speech Tail -->
                        <div class="absolute -bottom-3 left-4 w-6 h-6 bg-white border-b-2 border-r-2 border-blue-900 transform rotate-45"></div>
                     </div>
                 </div>
                 
                 <div class="mt-8 text-center max-w-md">
                     <h2 class="text-3xl font-bold mb-4">{{ title }}</h2>
                     <p class="text-blue-100 text-lg leading-relaxed">{{ subtitle }}</p>
                 </div>
             </div>

             <!-- Footer -->
             <div class="relative z-10 flex justify-between text-blue-200 text-sm">
                 <span>© 2026 LetsDeploy</span>
                 <span>v2.2</span>
             </div>
        </div>

        <!-- Right: Form Area -->
        <div class="flex items-center justify-center p-6 sm:p-12 lg:p-24 relative">
             <!-- Mobile Header -->
             <div class="lg:hidden absolute top-6 left-6">
                 <Link href="/" class="flex items-center gap-2">
                    <div class="w-8 h-8 rounded bg-blue-600 flex items-center justify-center text-white font-bold">L</div>
                 </Link>
             </div>

            <div class="w-full max-w-md space-y-8">
                <div class="text-center lg:text-left">
                    <h1 class="text-3xl font-bold tracking-tight text-slate-900 dark:text-white">
                        <slot name="header" />
                    </h1>
                     <p class="mt-2 text-slate-600 dark:text-slate-400">
                        <slot name="subHeader" />
                    </p>
                </div>

                <slot />
            </div>
        </div>
    </div>
</template>

<style scoped>
.animate-blob {
    animation: blob 7s infinite;
}
.animation-delay-2000 {
    animation-delay: 2s;
}
@keyframes blob {
    0% { transform: translate(0px, 0px) scale(1); }
    33% { transform: translate(30px, -50px) scale(1.1); }
    66% { transform: translate(-20px, 20px) scale(0.9); }
    100% { transform: translate(0px, 0px) scale(1); }
}
.animate-float {
    animation: float 6s ease-in-out infinite;
}
@keyframes float {
    0% { transform: translateY(0px); }
    50% { transform: translateY(-20px); }
    100% { transform: translateY(0px); }
}
</style>
