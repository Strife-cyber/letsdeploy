<script setup lang="ts">
import { ref, watch, onMounted } from 'vue';

const props = defineProps<{
    text: string;
    speed?: number;
    delay?: number;
}>();

const emit = defineEmits(['completed']);

const displayedText = ref('');
const showCursor = ref(true);

const startTyping = async () => {
    displayedText.value = '';
    showCursor.value = true;
    
    // Initial delay
    if (props.delay) {
        await new Promise(resolve => setTimeout(resolve, props.delay));
    }

    for (let i = 0; i < props.text.length; i++) {
        displayedText.value += props.text[i];
        await new Promise(resolve => setTimeout(resolve, props.speed || 30));
    }
    
    emit('completed');
    // keep cursor blinking for a bit then maybe hide? or keep it.
};

watch(() => props.text, () => {
    startTyping();
});

onMounted(() => {
    startTyping();
});
</script>

<template>
    <span class="inline-block">
        {{ displayedText }}<span class="animate-pulse text-blue-500 ml-0.5" v-if="showCursor">|</span>
    </span>
</template>
