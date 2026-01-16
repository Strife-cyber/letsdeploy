<script setup lang="ts">
import { computed } from 'vue';

const props = defineProps<{
    mood: 'neutral' | 'happy' | 'thinking' | 'sorry' | 'excited' | 'surprised';
    className?: string;
}>();

// Dynamic classes for SVG parts
const eyeClass = computed(() => {
    switch (props.mood) {
        case 'happy': return 'scale-y-10 origin-center'; // Squint/Smile eyes
        case 'excited': return 'scale-125 origin-center'; // Big eyes
        case 'surprised': return 'scale-y-125 scale-x-75 origin-center'; // Tall eyes
        case 'sorry': return 'translate-y-1 rotate-12'; // Sad eyes
        default: return '';
    }
});

const wingLeftClass = computed(() => {
    switch (props.mood) {
        case 'happy': return '-rotate-12 translate-y-[-2px]';
        case 'excited': return '-rotate-45 translate-y-[-10px] origin-bottom-right animate-flutter'; // Flap up
        case 'surprised': return '-rotate-12 translate-y-[-2px]';
        case 'thinking': return 'rotate-45 translate-x-[10px] translate-y-[-10px]'; // Hand on chin
        case 'sorry': return 'rotate-12 translate-y-[5px]';
        default: return '';
    }
});

const wingRightClass = computed(() => {
    switch (props.mood) {
        case 'happy': return 'animate-wave origin-bottom-left'; // Waving
        case 'excited': return 'rotate-45 translate-y-[-10px] origin-bottom-left animate-flutter'; // Flap up
        case 'surprised': return 'rotate-12 translate-y-[5px]';
        case 'sorry': return '-rotate-12 translate-y-[5px]';
        default: return '';
    }
});

const pupilClass = computed(() => {
    switch (props.mood) {
        case 'thinking': return 'translate-x-2 translate-y-[-2px]'; // Looking up/right
        case 'surprised': return 'scale-50'; // Small pupils
        case 'sorry': return 'translate-y-2'; // Looking down
        default: return '';
    }
});
</script>

<template>
    <div :class="['relative pt-5', className]"> <!-- pt-5 for hat space if needed -->
        <svg viewBox="0 0 200 200" fill="none" xmlns="http://www.w3.org/2000/svg" class="w-full h-full transition-all duration-500">
            
            <!-- Body -->
            <ellipse cx="100" cy="110" rx="60" ry="70" class="fill-indigo-500" />
            
            <!-- Belly -->
            <ellipse cx="100" cy="130" rx="35" ry="40" class="fill-orange-200" />
            <!-- Belly Feathers -->
            <path d="M85 120 Q92 125 100 120 T115 120" stroke="#FDBA74" stroke-width="3" stroke-linecap="round" class="opacity-50" />
            <path d="M85 135 Q92 140 100 135 T115 135" stroke="#FDBA74" stroke-width="3" stroke-linecap="round" class="opacity-50" />
            <path d="M90 150 Q100 155 110 150" stroke="#FDBA74" stroke-width="3" stroke-linecap="round" class="opacity-50" />

            <!-- Wings -->
            <g class="transition-transform duration-500 ease-out origin-center" :class="wingLeftClass">
                <path d="M40 110 Q25 130 45 160 Q35 120 40 110" class="fill-indigo-600" />
            </g>
            <g class="transition-transform duration-500 ease-out" :class="wingRightClass">
                <path d="M160 110 Q175 130 155 160 Q165 120 160 110" class="fill-indigo-600" />
            </g>

            <!-- Feet -->
            <path d="M85 175 L80 185 L90 185 Z" class="fill-orange-400" />
            <path d="M115 175 L110 185 L120 185 Z" class="fill-orange-400" />

            <!-- Face / Eyes Container -->
            <g class="transition-transform duration-300">
                <!-- Outer Eye Circles (Glasses effect) -->
                <circle cx="75" cy="80" r="22" class="fill-blue-200 stroke-indigo-800 stroke-4" />
                <circle cx="125" cy="80" r="22" class="fill-blue-200 stroke-indigo-800 stroke-4" />
                <!-- Bridge -->
                <path d="M97 80 L103 80" stroke="#3730A3" stroke-width="4" />

                <!-- Whites -->
                <g class="transition-transform duration-300" :class="eyeClass">
                    <circle cx="75" cy="80" r="15" class="fill-white" />
                    <circle cx="125" cy="80" r="15" class="fill-white" />
                </g>

                <!-- Pupils -->
                <g class="transition-transform duration-300" :class="pupilClass">
                    <circle cx="75" cy="80" r="6" class="fill-slate-900" />
                    <circle cx="125" cy="80" r="6" class="fill-slate-900" />
                    <!-- Shine -->
                    <circle cx="78" cy="77" r="2" class="fill-white" />
                    <circle cx="128" cy="77" r="2" class="fill-white" />
                </g>
                
                <!-- Beak -->
                <path d="M100 95 L92 88 L108 88 Z" class="fill-orange-500" />
            </g>

            <!-- Graduation Cap (Optional / Toggleable later) -->
            <g transform="translate(0, -5)">
                <path d="M70 45 L100 30 L130 45 L100 60 Z" class="fill-slate-700" />
                <path d="M130 45 L130 55" stroke="#334155" stroke-width="2" /> <!-- Tassel Holder -->
                <circle cx="130" cy="55" r="3" class="fill-yellow-400" /> <!-- Tassel Ball -->
            </g>

        </svg>
    </div>
</template>

<style scoped>
@keyframes wave {
    0%, 100% { transform: rotate(0deg); }
    25% { transform: rotate(-20deg); }
    75% { transform: rotate(10deg); }
}
.animate-wave {
    animation: wave 2s ease-in-out infinite;
}
@keyframes flutter {
    0%, 100% { transform: rotate(-45deg); }
    50% { transform: rotate(-35deg); }
}
.animate-flutter {
    animation: flutter 0.2s ease-in-out infinite;
}
</style>
