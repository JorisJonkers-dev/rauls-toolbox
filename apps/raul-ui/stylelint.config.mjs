// SPDX-License-Identifier: GPL-3.0-only
/* The style rules of the demo. They keep one look: colours and sizes come from the tokens, nothing forces its way past
   another rule, and selectors stay short. The legacy sheet (docs/design/demo/src/style.css) is not checked: it goes
   away page by page. */

/* sizes that must come from a token: a literal here is how two cards end up with different corners */
const TOKEN_ONLY = [
  '/^var\\(--/',
  '0',
  '50%',
  '999px',
  'inherit',
  'none',
]

export default {
  extends: ['stylelint-config-standard', 'stylelint-config-recommended-vue'],
  /* src/judge is a tool for comparing two versions, not part of the app's look */
  ignoreFiles: ['dist/**', 'node_modules/**', 'src/judge/**'],
  rules: {
    /* a rule that needs !important is fighting another rule: fix the other rule */
    'declaration-no-important': true,
    /* colours only from the tokens */
    'color-no-hex': true,
    'color-named': 'never',
    'function-disallowed-list': ['rgb', 'rgba', 'hsl', 'hsla'],
    /* short selectors: no ids, no chains that outweigh everything else */
    'selector-max-id': 0,
    'selector-max-specificity': '0,5,1',
    'selector-max-compound-selectors': 5,
    'max-nesting-depth': 3,
    'declaration-property-value-allowed-list': { 'border-radius': TOKEN_ONLY },
    /* the code style is the linter's default, minus what does not fit the class names in use */
    'selector-class-pattern': null,
    'custom-property-pattern': null,
    'keyframes-name-pattern': null,
    'no-descending-specificity': null,
    /* a disable comment must say why */
    'comment-empty-line-before': null,
  },
  overrides: [
    /* the tokens are where the literal values live */
    {
      files: ['src/ui/tokens.css'],
      rules: { 'color-no-hex': null, 'function-disallowed-list': null, 'declaration-property-value-allowed-list': null },
    },
  ],
}
