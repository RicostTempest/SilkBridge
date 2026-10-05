<template>
  <div ref="containerRef" class="body-json-editor"></div>
</template>

<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from 'vue';
import { EditorState } from '@codemirror/state';
import { EditorView, keymap, lineNumbers, placeholder } from '@codemirror/view';
import { defaultKeymap, history, historyKeymap, indentWithTab } from '@codemirror/commands';
import { bracketMatching, foldGutter, indentOnInput } from '@codemirror/language';
import { linter } from '@codemirror/lint';
import { json, jsonParseLinter } from '@codemirror/lang-json';

const props = withDefaults(defineProps<{
  modelValue: string;
  placeholder?: string;
  readOnly?: boolean;
}>(), {
  placeholder: '{ }',
  readOnly: false
});

const emit = defineEmits<{
  (event: 'update:modelValue', value: string): void;
}>();

const containerRef = ref<HTMLDivElement | null>(null);
let editorView: EditorView | null = null;

function buildExtensions() {
  return [
    lineNumbers(),
    foldGutter(),
    history(),
    bracketMatching(),
    indentOnInput(),
    json(),
    linter(jsonParseLinter(), { delay: 200 }),
    keymap.of([indentWithTab, ...defaultKeymap, ...historyKeymap]),
    placeholder(props.placeholder),
    EditorState.readOnly.of(props.readOnly),
    EditorView.lineWrapping,
    EditorView.theme({
      '&': {
        minHeight: '320px',
        border: '1px solid var(--border-subtle)',
        borderRadius: '8px',
        backgroundColor: '#fbfcfe',
        color: 'var(--text-primary)',
        fontFamily: 'var(--font-mono)',
        fontSize: '13px'
      },
      '&.cm-focused': {
        outline: 'none',
        borderColor: '#cfc7ff',
        boxShadow: '0 0 0 2px rgba(124, 92, 255, 0.12)'
      },
      '.cm-scroller': {
        minHeight: '320px',
        fontFamily: 'var(--font-mono)'
      },
      '.cm-content': {
        padding: '10px 0 14px'
      },
      '.cm-line': {
        padding: '0 14px'
      },
      '.cm-gutters': {
        borderRight: '1px solid var(--border-subtle)',
        borderTopLeftRadius: '8px',
        borderBottomLeftRadius: '8px',
        backgroundColor: '#f5f7fb',
        color: '#9aa4b2'
      },
      '.cm-activeLine': {
        backgroundColor: 'rgba(124, 92, 255, 0.06)'
      },
      '.cm-activeLineGutter': {
        backgroundColor: '#eef1ff',
        color: '#68758a'
      },
      '.cm-selectionBackground, ::selection': {
        backgroundColor: 'rgba(124, 92, 255, 0.18) !important'
      },
      '.cm-tooltip.cm-tooltip-lint': {
        border: '1px solid var(--border-default)',
        borderRadius: '8px',
        boxShadow: '0 10px 24px rgba(15, 23, 42, 0.08)'
      }
    }),
    EditorView.updateListener.of((update) => {
      if (!update.docChanged) {
        return;
      }
      const value = update.state.doc.toString();
      if (value !== props.modelValue) {
        emit('update:modelValue', value);
      }
    })
  ];
}

onMounted(() => {
  if (!containerRef.value) {
    return;
  }
  editorView = new EditorView({
    state: EditorState.create({
      doc: props.modelValue,
      extensions: buildExtensions()
    }),
    parent: containerRef.value
  });
});

watch(() => props.modelValue, (value) => {
  if (!editorView) {
    return;
  }
  const currentValue = editorView.state.doc.toString();
  if (value === currentValue) {
    return;
  }
  editorView.dispatch({
    changes: { from: 0, to: currentValue.length, insert: value }
  });
});

watch(() => props.readOnly, () => {
  if (!editorView) {
    return;
  }
  const currentValue = editorView.state.doc.toString();
  editorView.setState(EditorState.create({
    doc: currentValue,
    extensions: buildExtensions()
  }));
});

onBeforeUnmount(() => {
  editorView?.destroy();
  editorView = null;
});
</script>
