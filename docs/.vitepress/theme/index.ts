import DefaultTheme from 'vitepress/theme';
import type { Theme } from 'vitepress';
import '@fontsource/inter/400.css';
import '@fontsource/inter/500.css';
import '@fontsource/inter/600.css';
import '@fontsource/jetbrains-mono/400.css';
import '@fontsource/jetbrains-mono/500.css';
import './custom.css';
import MermaidBlock from './MermaidBlock.vue';

export default {
  extends: DefaultTheme,
  enhanceApp({ app }) {
    app.component('MermaidBlock', MermaidBlock);
  },
} satisfies Theme;
