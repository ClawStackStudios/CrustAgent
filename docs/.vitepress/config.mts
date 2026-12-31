import { defineConfig } from 'vitepress';

export default defineConfig({
  base: process.env.VITEPRESS_BASE || '/',
  title: 'CrustAgent',
  description:
    'A lean, local-first desktop AI pair-programming harness built around security, living memory, and collaborative friction.',
  appearance: 'force-dark',
  cleanUrls: true,
  lastUpdated: false,

  head: [
    ['meta', { name: 'theme-color', content: '#0d1117' }],
  ],

  markdown: {
    theme: 'github-dark-default',
    config(md) {
      const defaultFence = md.renderer.rules.fence;
      md.renderer.rules.fence = (tokens, idx, options, env, self) => {
        const token = tokens[idx];
        if (token.info.trim().toLowerCase() === 'mermaid') {
          const encoded = encodeURIComponent(token.content);
          return `<MermaidBlock code="${encoded}" />`;
        }
        return defaultFence
          ? defaultFence(tokens, idx, options, env, self)
          : self.renderToken(tokens, idx, options);
      };
    },
  },

  themeConfig: {
    siteTitle: 'CrustAgent',
    search: {
      provider: 'local',
    },
    nav: [
      { text: 'Philosophy', link: '/guide/philosophy' },
      { text: 'Quickstart', link: '/guide/quickstart' },
      { text: 'Architecture', link: '/architecture/overview' },
      { text: 'Security & Modes', link: '/security/modes-and-gates' },
      { text: 'Customizations', link: '/customizations/cascading-rules' },
    ],
    sidebar: [
      {
        text: 'Philosophy & Why CrustAgent',
        items: [
          { text: 'Two Minds, One Artifact', link: '/guide/philosophy' },
          { text: 'What CrustAgent Does Differently', link: '/guide/how-it-differs' },
        ],
      },
      {
        text: 'Start From Zero',
        items: [
          { text: 'Cold-Zero Quickstart', link: '/guide/quickstart' },
          { text: '3-Pane Workbench, Brain & Shortcuts', link: '/guide/workbench' },
          { text: 'Automations, Dreamer & 9-Tab Settings', link: '/guide/automations-and-settings' },
          { text: 'Troubleshooting & Platform FAQ', link: '/guide/troubleshooting' },
        ],
      },
      {
        text: 'How It Ticks (Architecture)',
        items: [
          { text: 'Top-Level System Overview', link: '/architecture/overview' },
          { text: 'Context Shaping & Metabolic Memory', link: '/architecture/context-and-memory' },
          { text: 'Agent Loop, Slash Modes & Compass', link: '/architecture/conscience-and-loop' },
          { text: '32-Tool Reference & Mode Locks', link: '/architecture/tools-and-modes' },
        ],
      },
      {
        text: 'Usage Layers & Security',
        items: [
          { text: 'Default vs. Turbo Modes & Gates', link: '/security/modes-and-gates' },
          { text: 'OWASP Key, Network & Taint Hygiene', link: '/security/key-and-network-hygiene' },
        ],
      },
      {
        text: 'Customizations & Cascade',
        items: [
          { text: 'AGENTS.md & CRUSTAGENT.md Cascade', link: '/customizations/cascading-rules' },
          { text: 'Global Identity & /interview', link: '/customizations/identity-and-interview' },
          { text: 'Skills, Workflows & 4-Tier / Router', link: '/customizations/skills-and-workflows' },
          { text: 'Plugins & Lifecycle Hooks', link: '/customizations/plugins-and-hooks' },
        ],
      },
    ],
    outline: {
      level: [2, 3],
      label: 'On this page',
    },
    footer: {
      message: 'Local-first desktop pair-programming harness · MIT Licensed',
      copyright: 'CrustAgent v0.0.0-alpha.1',
    },
  },
});
