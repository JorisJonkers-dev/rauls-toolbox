// SPDX-License-Identifier: GPL-3.0-only
/* The estate's lint rules (the same as home-portal), plus one rule of this demo: pages, Setup steps, parts and dialogs only put the
   shared components together. They may not use raw HTML elements, class or style attributes, or a <style> block; that is what keeps one look everywhere. */
import antfu from '@antfu/eslint-config'

const RAW_HTML = [
  'div',
  'span',
  'section',
  'main',
  'header',
  'footer',
  'nav',
  'button',
  'input',
  'select',
  'textarea',
  'label',
  'p',
  'h1',
  'h2',
  'h3',
  'ul',
  'ol',
  'li',
  'table',
  'tr',
  'td',
  'th',
  'a',
  'img',
  'svg',
  'b',
  'i',
  'em',
  'strong',
  'small',
  'details',
  'summary',
  'dl',
  'dt',
  'dd',
]

/* the folders that only put the shared components together */
const PAGES = [
  'src/pages',
  'src/setup',
  'src/parts',
  'src/dialogs',
]

export default antfu(
  {
    vue: true,
    typescript: true,
    formatters: false,
    ignores: [
      'dist/**',
      'node_modules/**',
      'src/service/jobs.gen.ts',
      'src/service/jobs.json',
    ],
  },
  {
    rules: {
      'style/brace-style': ['error', '1tbs'],
      'style/arrow-parens': ['error', 'always'],
      'style/quotes': [
        'error',
        'single',
        { avoidEscape: true },
      ],
      'style/member-delimiter-style': [
        'error',
        {
          multiline: { delimiter: 'none' },
          singleline: { delimiter: 'semi' },
        },
      ],
      'antfu/if-newline': 'off',
      'no-console': 'warn',
      'ts/no-explicit-any': 'error',
      'ts/explicit-function-return-type': [
        'error',
        {
          allowExpressions: true,
          allowTypedFunctionExpressions: true,
          allowHigherOrderFunctions: true,
        },
      ],
      'ts/consistent-type-assertions': [
        'warn',
        { assertionStyle: 'never' },
      ],
    },
  },
  {
    /* the tests run with the runner of Node (scripts/test.ts), which needs no package */
    files: ['**/*.test.ts'],
    rules: { 'test/no-import-node-test': 'off' },
  },
  {
    /* a flow reads what a person sees: `textContent` also has what is hidden */
    files: ['flows/**/*.ts'],
    rules: { 'unicorn/prefer-dom-node-text-content': 'off' },
  },
  {
    files: ['**/*.vue'],
    rules: {
      'vue/define-emits-declaration': 'error',
      'vue/define-props-declaration': 'error',
      'vue/no-required-prop-with-default': 'error',
      'vue/require-prop-types': 'error',
      'vue/singleline-html-element-content-newline': 'off',
      'vue/html-closing-bracket-newline': 'off',
      'vue/html-indent': 'off',
      'vue/html-self-closing': [
        'error',
        {
          html: { void: 'any', normal: 'always', component: 'always' },
          svg: 'always',
          math: 'always',
        },
      ],
      'vue/max-len': [
        'error',
        {
          code: 120,
          template: 120,
          ignoreUrls: true,
          ignoreStrings: true,
          ignoreTemplateLiterals: true,
          ignoreHTMLAttributeValues: true,
          ignoreComments: true,
        },
      ],
    },
  },
  {
    /* a fixed style attribute is styling outside the component's style block: nowhere, the gallery included */
    files: ['**/*.vue'],
    rules: {
      'vue/no-restricted-static-attribute': [
        'error',
        { key: 'style', message: 'No inline styles: use a class of the component, or a prop.' },
      ],
    },
  },
  {
    files: PAGES.map((folder) => `${folder}/**/*.{ts,vue}`),
    rules: {
      /* a page reads jobs through src/service and nothing else reaches the program; what a page still makes up comes from
         made-up.ts, so the import says so */
      'no-restricted-imports': [
        'error',
        {
          patterns: [
            { regex: 'service/', message: 'Import from ../service only.' },
            { regex: '(bridge|mock)$', message: 'Import from ../made-up, so it shows that the page is not real yet.' },
            {
              group: ['@tauri-apps/*'],
              message: 'Only a wire of the service talks to the desktop shell.',
            },
          ],
        },
      ],
      'no-restricted-globals': [
        'error',
        { name: 'fetch', message: 'A page reads nothing itself: use a job.' },
      ],
    },
  },
  {
    /* the window's program is reached through one file */
    files: ['src/**/*.{ts,vue}'],
    ignores: ['src/service/desktop.ts'],
    rules: {
      'no-restricted-syntax': [
        'error',
        'TSEnumDeclaration[const=true]',
        'TSExportAssignment',
        {
          selector: ':matches(Identifier[name=/^__TAURI/], Literal[value=/^__TAURI/])',
          message: 'Only src/service/desktop.ts talks to the desktop shell.',
        },
      ],
    },
  },
  {
    /* the site shows titles and notes that strangers wrote, so they are text and never HTML; and it asks nobody for anything */
    files: ['src/site/**/*.{ts,vue}'],
    rules: {
      'vue/no-v-html': 'error',
      'no-restricted-properties': [
        'error',
        ...[
          'innerHTML',
          'outerHTML',
          'insertAdjacentHTML',
          'write',
        ].map((property) => ({ property, message: 'Show it as text.' })),
      ],
      'no-restricted-globals': [
        'error',
        ...[
          'fetch',
          'XMLHttpRequest',
          'WebSocket',
          'EventSource',
        ].map((name) => ({ name, message: 'The data is in the page.' })),
      ],
    },
  },
  {
    files: PAGES.map((folder) => `${folder}/**/*.vue`),
    rules: {
      'vue/no-restricted-html-elements': [
        'error',
        ...RAW_HTML.map((element) => ({ element, message: 'Pages only use the shared components from src/ui. Add or extend a component there instead.' })),
      ],
      'vue/no-restricted-static-attribute': [
        'error',
        { key: 'class', message: 'Pages carry no styling: the components own it.' },
        { key: 'style', message: 'Pages carry no styling: the components own it.' },
      ],
      'vue/no-restricted-v-bind': [
        'error',
        { argument: 'class', message: 'Pages carry no styling: the components own it.' },
        { argument: 'style', message: 'Pages carry no styling: the components own it.' },
      ],
      'vue/no-restricted-block': [
        'error',
        { element: 'style', message: 'Pages carry no styling: the components own it.' },
      ],
    },
  },
)
