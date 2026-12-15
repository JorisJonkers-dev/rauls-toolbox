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

export default antfu(
  {
    vue: true,
    typescript: true,
    formatters: false,
    ignores: ['dist/**', 'node_modules/**'],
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
    files: [
      'src/pages/**/*.vue',
      'src/setup/**/*.vue',
      'src/parts/**/*.vue',
      'src/dialogs/**/*.vue',
    ],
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
