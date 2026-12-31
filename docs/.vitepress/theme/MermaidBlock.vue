<script setup lang="ts">
import { onMounted, ref } from 'vue';

const props = defineProps<{ code: string }>();
const svg = ref('');
const failed = ref(false);

onMounted(async () => {
  try {
    const mermaid = (await import('mermaid')).default;
    mermaid.initialize({
      startOnLoad: false,
      theme: 'dark',
      securityLevel: 'strict',
      themeVariables: {
        background: '#0d1117',
        primaryColor: '#131820',
        primaryTextColor: '#e6edf3',
        primaryBorderColor: '#38bdf8',
        lineColor: '#64748b',
        secondaryColor: '#161b22',
        tertiaryColor: '#1e1b4b',
        fontFamily: 'Inter, ui-sans-serif, system-ui, sans-serif',
      },
    });
    const decoded = decodeURIComponent(props.code);
    const id = `ca-mermaid-${Math.random().toString(36).slice(2, 10)}`;
    const rendered = await mermaid.render(id, decoded);
    svg.value = rendered.svg;
  } catch {
    failed.value = true;
  }
});
</script>

<template>
  <div class="ca-mermaid-card">
    <div v-if="svg" class="ca-mermaid-svg" v-html="svg" />
    <pre v-else-if="failed" class="ca-mermaid-fallback">{{ decodeURIComponent(props.code) }}</pre>
    <div v-else class="ca-mermaid-loading">Rendering diagram…</div>
  </div>
</template>

<style scoped>
.ca-mermaid-card {
  margin: 1.25rem 0;
  padding: 1.15rem;
  border-radius: 20px;
  border: 1px solid #262c36;
  background: #131820;
  overflow-x: auto;
}
.ca-mermaid-svg :deep(svg) {
  display: block;
  margin: 0 auto;
  max-width: 100%;
  height: auto;
}
.ca-mermaid-loading,
.ca-mermaid-fallback {
  margin: 0;
  font-family: var(--vp-font-family-mono);
  font-size: 0.78rem;
  color: #94a3b8;
}
</style>
