<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import { ArrowRight, Check, Server, Database, Globe, Lock } from 'lucide-vue-next';
import { ref } from 'vue';


import Navbar from '@/components/Navbar.vue';
import OwlAvatar from '@/components/OwlAvatar.vue';
import TypewriterText from '@/components/TypewriterText.vue';
import { Button } from '@/components/ui/button';
import { register } from '@/routes';
import type { Plan } from '@/types';

defineProps<{
    canLogin?: boolean;
    canRegister?: boolean;
    plans?: Plan[];
}>();

const avatarMood = ref<'neutral' | 'happy' | 'thinking' | 'sorry'>('happy');

// Change mood on interaction
const handleHeroHover = () => { avatarMood.value = 'happy'; };
const handleHeroLeave = () => { avatarMood.value = 'neutral'; };

const features = [
    { title: 'Zero Config Deployment', description: 'Push your code and we handle the rest.', icon: Server },
    { title: 'Managed Databases', description: 'One-click PostgreSQL and MySQL provisioning.', icon: Database },
    { title: 'Custom Domains', description: 'Map your own domains with automatic SSL.', icon: Globe },
    { title: 'Enterprise Security', description: 'Bank-grade encryption and firewalls.', icon: Lock }
];

const stacks = {
    backends: [
        { name: 'Laravel', logo: '/images/stacks/laravel.svg' },
        { name: 'Node.js', logo: '/images/stacks/node.svg' },
    ],
    frontends: [
        { name: 'Vue.js', logo: '/images/stacks/vue.svg' },
        { name: 'React', logo: '/images/stacks/react.svg' },
    ],
    databases: [
        { name: 'PostgreSQL', logo: '/images/stacks/postgres.svg' },
        { name: 'MySQL', logo: '/images/stacks/mysql.svg' },
    ]
};
</script>

<template>
    <Head title="Deploy Student Projects Easily" />

    <div class="min-h-screen bg-slate-50 dark:bg-zinc-950 font-sans selection:bg-blue-200 dark:selection:bg-blue-900 transition-colors duration-300">
        <Navbar :can-login="canLogin" :can-register="canRegister" />

        <!-- Hero Section -->
        <section class="relative h-screen pt-32 pb-20 px-6 md:px-12 overflow-hidden">
            <!-- Background Decoration -->
            <div class="absolute top-0 right-0 w-1/2 h-full bg-blue-100/30 dark:bg-blue-900/10 skew-x-12 transform origin-top-right pointer-events-none"></div>
            <div class="absolute top-20 left-20 w-64 h-64 bg-indigo-500/10 rounded-full blur-3xl animate-pulse"></div>

            <div class="max-w-7xl mx-auto grid grid-cols-1 lg:grid-cols-2 gap-12 items-center relative z-10">
                <!-- Left: Text Content -->
                <div class="space-y-8 animate-in slide-in-from-left duration-700">
                    <div class="inline-flex items-center gap-2 px-3 py-1 rounded-full bg-blue-100 dark:bg-blue-900/30 text-blue-700 dark:text-blue-300 text-sm font-medium">
                        <span class="relative flex h-2 w-2">
                          <span class="animate-ping absolute inline-flex h-full w-full rounded-full bg-blue-400 opacity-75"></span>
                          <span class="relative inline-flex rounded-full h-2 w-2 bg-blue-500"></span>
                        </span>
                        v2.0 is now live
                    </div>

                    <h1 class="text-5xl md:text-6xl font-extrabold text-slate-900 dark:text-white leading-tight tracking-tight">
                        Deploy your next <br />
                        <span class="text-transparent bg-clip-text bg-gradient-to-r from-blue-600 to-indigo-500">
                            big idea
                        </span> in seconds.
                    </h1>

                    <p class="text-xl text-slate-600 dark:text-slate-400 max-w-lg leading-relaxed">
                        The student-friendly platform for hosting Laravel, Node.js, and static sites.
                        <TypewriterText text=" No DevOps degree required." :delay="1500" class="text-blue-600 font-medium" />
                    </p>

                    <div class="flex items-center gap-4 pt-4">

                        <Link :href="register.url()" v-if="canRegister">
                            <Button size="lg" class="h-14 px-8 text-lg rounded-xl bg-blue-600 hover:bg-blue-700 shadow-xl shadow-blue-500/20 transition-transform hover:-translate-y-1">
                                Start Deploying <ArrowRight class="ml-2 w-5 h-5" />
                            </Button>
                        </Link>
                        <Button variant="outline" size="lg" class="h-14 px-8 text-lg rounded-xl border-slate-300 dark:border-zinc-700 hover:bg-slate-100 dark:hover:bg-zinc-800 text-slate-700 dark:text-slate-200">
                            View Documentation
                        </Button>
                    </div>
                </div>

                <!-- Right: Interactive Avatar Display -->
                <div class="relative flex justify-center lg:justify-end" @mouseenter="handleHeroHover" @mouseleave="handleHeroLeave">
                    <div class="relative w-80 h-80 md:w-96 md:h-96 bg-white dark:bg-zinc-900 rounded-3xl shadow-2xl shadow-blue-500/10 border border-slate-100 dark:border-zinc-800 flex items-center justify-center overflow-hidden group">
                        <!-- Grid Background -->
                        <div class="absolute inset-0 bg-[linear-gradient(to_right,#80808012_1px,transparent_1px),linear-gradient(to_bottom,#80808012_1px,transparent_1px)] bg-[size:24px_24px]"></div>
                        <!-- Color Blurs -->
                        <div class="absolute top-0 right-0 w-32 h-32 bg-blue-400/20 blur-3xl"></div>
                        <div class="absolute bottom-0 left-0 w-32 h-32 bg-indigo-400/20 blur-3xl"></div>

                        <!-- The Owl -->
                        <OwlAvatar :mood="avatarMood" className="w-64 h-64 drop-shadow-2xl transition-transform duration-500 group-hover:scale-110" />

                        <!-- Floating Badge -->
                        <div class="absolute bottom-6 left-6 bg-white/90 dark:bg-zinc-800/90 backdrop-blur px-4 py-2 rounded-lg shadow-lg border border-slate-100 dark:border-zinc-700 text-sm font-medium flex items-center gap-2 animate-bounce delay-1000 text-slate-800 dark:text-slate-100">
                            <span>👋</span> "Hi! I'm Owl."
                        </div>
                    </div>
                </div>
            </div>
        </section>

        <!-- Guide Section (How it works) -->
        <section class="h-screen py-24 bg-white dark:bg-zinc-900 relative">
             <div class="absolute top-10 left-10 w-24 h-24 hidden lg:block opacity-10 grayscale hover:grayscale-0 transition-all">
                <OwlAvatar mood="thinking" />
            </div>

            <div class="max-w-7xl mx-auto px-6 md:px-12">
                <div class="text-center mb-16">
                    <h2 class="text-3xl font-bold text-slate-900 dark:text-white mb-4">Your Journey to Deployment</h2>
                    <p class="text-slate-600 dark:text-slate-400">I'll guide you through every step. It's as easy as 1-2-3.</p>
                </div>

                <div class="grid grid-cols-1 md:grid-cols-3 gap-8">
                    <!-- Step 1 -->
                    <div class="relative p-8 rounded-2xl bg-slate-50 dark:bg-zinc-800/50 border border-slate-100 dark:border-zinc-700">
                        <div class="absolute -top-6 left-8 w-12 h-12 bg-blue-600 rounded-xl flex items-center justify-center text-white font-bold text-xl shadow-lg shadow-blue-500/30">1</div>
                        <h3 class="mt-4 text-xl font-bold text-slate-900 dark:text-white mb-2">Connect Git</h3>
                        <p class="text-slate-600 dark:text-slate-400">Link your GitHub repository. I'll analyze your `package.json` or `composer.json` automatically.</p>
                    </div>
                    <!-- Step 2 -->
                    <div class="relative p-8 rounded-2xl bg-slate-50 dark:bg-zinc-800/50 border border-slate-100 dark:border-zinc-700">
                         <div class="absolute -top-6 left-8 w-12 h-12 bg-indigo-600 rounded-xl flex items-center justify-center text-white font-bold text-xl shadow-lg shadow-indigo-500/30">2</div>
                        <h3 class="mt-4 text-xl font-bold text-slate-900 dark:text-white mb-2">Configure</h3>
                        <p class="text-slate-600 dark:text-slate-400">Choose your environment variables and database. I'll suggest the best settings for you.</p>
                    </div>
                    <!-- Step 3 -->
                    <div class="relative p-8 rounded-2xl bg-slate-50 dark:bg-zinc-800/50 border border-slate-100 dark:border-zinc-700">
                         <div class="absolute -top-6 left-8 w-12 h-12 bg-teal-500 rounded-xl flex items-center justify-center text-white font-bold text-xl shadow-lg shadow-teal-500/30">3</div>
                        <h3 class="mt-4 text-xl font-bold text-slate-900 dark:text-white mb-2">Deploy!</h3>
                        <p class="text-slate-600 dark:text-slate-400">Push to main or click "Deploy". Watching those build logs turn green is the best feeling.</p>
                    </div>
                </div>
            </div>
        </section>

        <!-- Stack Showcase -->
        <section id="stack" class="h-screen py-24 bg-slate-50 dark:bg-zinc-950 border-t border-slate-200 dark:border-zinc-800">
             <div class="max-w-7xl mx-auto px-6 md:px-12">
                 <div class="text-center mb-16">
                     <h2 class="text-3xl font-bold text-slate-900 dark:text-white mb-4">We speak your language</h2>
                     <p class="text-slate-600 dark:text-slate-400">Native support for the most popular frameworks and databases.</p>
                 </div>

                 <div class="grid grid-cols-1 md:grid-cols-3 gap-12 text-center">
                     <!-- Backends -->
                     <div class="space-y-6">
                         <h3 class="text-lg font-semibold text-slate-400 uppercase tracking-wider">Backends</h3>
                         <div class="flex flex-wrap justify-center gap-6">
                             <div v-for="tech in stacks.backends" :key="tech.name" class="group flex flex-col items-center gap-3 p-4 rounded-xl bg-white dark:bg-zinc-900 border border-slate-200 dark:border-zinc-800 hover:border-blue-500 dark:hover:border-blue-500 transition-colors shadow-sm w-32 h-32 justify-center">
                                 <img :src="tech.logo" :alt="tech.name" class="w-12 h-12 object-contain group-hover:scale-110 transition-transform duration-300" />
                                 <span class="text-sm font-medium text-slate-700 dark:text-slate-300">{{ tech.name }}</span>
                             </div>
                         </div>
                     </div>

                     <!-- Frontends -->
                     <div class="space-y-6">
                         <h3 class="text-lg font-semibold text-slate-400 uppercase tracking-wider">Frontends</h3>
                         <div class="flex flex-wrap justify-center gap-6">
                             <div v-for="tech in stacks.frontends" :key="tech.name" class="group flex flex-col items-center gap-3 p-4 rounded-xl bg-white dark:bg-zinc-900 border border-slate-200 dark:border-zinc-800 hover:border-indigo-500 dark:hover:border-indigo-500 transition-colors shadow-sm w-32 h-32 justify-center">
                                 <img :src="tech.logo" :alt="tech.name" class="w-12 h-12 object-contain group-hover:scale-110 transition-transform duration-300" />
                                 <span class="text-sm font-medium text-slate-700 dark:text-slate-300">{{ tech.name }}</span>
                             </div>
                         </div>
                     </div>

                     <!-- Databases -->
                     <div class="space-y-6">
                         <h3 class="text-lg font-semibold text-slate-400 uppercase tracking-wider">Databases</h3>
                         <div class="flex flex-wrap justify-center gap-6">
                             <div v-for="tech in stacks.databases" :key="tech.name" class="group flex flex-col items-center gap-3 p-4 rounded-xl bg-white dark:bg-zinc-900 border border-slate-200 dark:border-zinc-800 hover:border-teal-500 dark:hover:border-teal-500 transition-colors shadow-sm w-32 h-32 justify-center">
                                 <img :src="tech.logo" :alt="tech.name" class="w-12 h-12 object-contain group-hover:scale-110 transition-transform duration-300" />
                                 <span class="text-sm font-medium text-slate-700 dark:text-slate-300">{{ tech.name }}</span>
                             </div>
                         </div>
                     </div>
                 </div>
             </div>
        </section>

        <!-- Pricing Section -->
        <section id="pricing" class="py-24 bg-white dark:bg-zinc-900 border-t border-slate-100 dark:border-zinc-800">
            <div class="max-w-7xl mx-auto px-6 md:px-12">
                 <div class="text-center mb-16 relative">
                     <div class="absolute right-0 top-0 hidden lg:block animate-bounce">
                         <!-- Small tooltip from owl -->
                         <div class="bg-blue-100 dark:bg-blue-900 text-blue-800 dark:text-blue-200 px-3 py-1 rounded-full text-sm mb-2">Student discounts available!</div>
                         <OwlAvatar mood="happy" className="w-16 h-16" />
                     </div>
                     <h2 class="text-3xl font-bold text-slate-900 dark:text-white mb-4">Simple, Transparent Pricing</h2>
                     <p class="text-slate-600 dark:text-slate-400">Start specifically for free. Upgrade when you need more power.</p>
                 </div>

                 <div class="grid grid-cols-1 md:grid-cols-3 gap-8">
                     <!-- Fallback Plans if DB is empty -->
                     <template v-if="!plans || plans.length === 0">
                        <!-- Free Plan -->
                        <div class="p-8 rounded-3xl border border-slate-200 dark:border-zinc-700 bg-white dark:bg-zinc-900/50 hover:border-blue-400 dark:hover:border-blue-600 transition-colors relative overflow-hidden">
                            <h3 class="text-xl font-bold text-slate-900 dark:text-white">Hobby</h3>
                            <div class="mt-4 flex items-baseline gap-1">
                                <span class="text-4xl font-extrabold text-slate-900 dark:text-white">$0</span>
                                <span class="text-slate-500">/mo</span>
                            </div>
                            <ul class="mt-8 space-y-4">
                                <li class="flex items-center gap-3 text-slate-600 dark:text-slate-400"><Check class="w-5 h-5 text-green-500" /> 1 Project</li>
                                <li class="flex items-center gap-3 text-slate-600 dark:text-slate-400"><Check class="w-5 h-5 text-green-500" /> 512MB RAM</li>
                                <li class="flex items-center gap-3 text-slate-600 dark:text-slate-400"><Check class="w-5 h-5 text-green-500" /> Community Support</li>
                            </ul>
                            <Button class="w-full mt-8 rounded-xl bg-slate-900 dark:bg-slate-100 text-white dark:text-zinc-900 hover:bg-slate-800">Start for Free</Button>
                        </div>

                         <!-- Pro Plan -->
                        <div class="p-8 rounded-3xl border-2 border-blue-500 dark:border-blue-500 bg-blue-50/50 dark:bg-blue-900/10 relative overflow-hidden transform md:-translate-y-4 shadow-xl">
                            <div class="absolute top-0 right-0 bg-blue-500 text-white text-xs font-bold px-3 py-1 rounded-bl-xl uppercase tracking-wider">Popular</div>
                            <h3 class="text-xl font-bold text-slate-900 dark:text-white">Student Pro</h3>
                            <div class="mt-4 flex items-baseline gap-1">
                                <span class="text-4xl font-extrabold text-slate-900 dark:text-white">$5</span>
                                <span class="text-slate-500">/mo</span>
                            </div>
                            <ul class="mt-8 space-y-4">
                                <li class="flex items-center gap-3 text-slate-600 dark:text-slate-400"><Check class="w-5 h-5 text-blue-500" /> 5 Projects</li>
                                <li class="flex items-center gap-3 text-slate-600 dark:text-slate-400"><Check class="w-5 h-5 text-blue-500" /> 1GB RAM / Project</li>
                                <li class="flex items-center gap-3 text-slate-600 dark:text-slate-400"><Check class="w-5 h-5 text-blue-500" /> Priority Support</li>
                                <li class="flex items-center gap-3 text-slate-600 dark:text-slate-400"><Check class="w-5 h-5 text-blue-500" /> Free Database</li>
                            </ul>
                            <Button class="w-full mt-8 rounded-xl bg-blue-600 text-white hover:bg-blue-700 shadow-lg shadow-blue-500/20">Get Started</Button>
                        </div>
                     </template>

                     <!-- Dynamic Plans Loop -->
                     <template v-else v-for="plan in plans" :key="plan.id">
                        <div class="p-8 rounded-3xl border border-slate-200 dark:border-zinc-700 bg-white dark:bg-zinc-900/50 hover:border-blue-400 transition-colors">
                            <h3 class="text-xl font-bold text-slate-900 dark:text-white">{{ plan.name }}</h3>
                            <div class="mt-4 flex items-baseline gap-1">
                                <span class="text-4xl font-extrabold text-slate-900 dark:text-white">{{ plan.price || '9' }} Francs</span>
                                <span class="text-slate-500">/mo</span>
                            </div>
                             <ul class="mt-8 space-y-4">
                                <li class="flex items-center gap-3 text-slate-600 dark:text-slate-400"><Check class="w-5 h-5 text-green-500" /> {{ plan.projects_allowed || 1 }} Projects</li>
                                <li class="flex items-center gap-3 text-slate-600 dark:text-slate-400"><Check class="w-5 h-5 text-green-500" /> {{ plan.ram }}GB RAM</li>
                                <li class="flex items-center gap-3 text-slate-600 dark:text-slate-400"><Check class="w-5 h-5 text-green-500" /> {{ plan.storage || 10 }}GB Storage</li>
                            </ul>
                             <Button class="w-full mt-8 rounded-xl bg-slate-900 dark:bg-slate-100 text-white dark:text-zinc-900">Select Plan</Button>
                        </div>
                     </template>
                 </div>
            </div>
        </section>

        <!-- Footer -->
        <footer class="py-12 border-t border-slate-200 dark:border-zinc-800 bg-slate-50 dark:bg-zinc-950">
            <div class="max-w-7xl mx-auto px-6 md:px-12 flex flex-col md:flex-row justify-between items-center gap-6">
                <div class="flex items-center gap-2">
                    <div class="w-8 h-8 rounded-lg bg-slate-200 dark:bg-zinc-800 flex items-center justify-center text-slate-600 dark:text-zinc-400 font-bold">L</div>
                    <span class="text-slate-500 text-sm">© 2026 LetsDeploy. All rights reserved.</span>
                </div>
                <div class="flex gap-8 text-sm">
                    <a href="#" class="text-slate-500 hover:text-blue-600 transition-colors">Privacy</a>
                    <a href="#" class="text-slate-500 hover:text-blue-600 transition-colors">Terms</a>
                    <a href="#" class="text-slate-500 hover:text-blue-600 transition-colors">Twitter</a>
                    <a href="#" class="text-slate-500 hover:text-blue-600 transition-colors">Docs</a>
                </div>
            </div>
        </footer>

    </div>
</template>
