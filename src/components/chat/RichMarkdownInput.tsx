import { useEffect, useRef } from 'react';
import { EditorContent, useEditor } from '@tiptap/react';
import StarterKit from '@tiptap/starter-kit';
import Placeholder from '@tiptap/extension-placeholder';
import { Markdown } from 'tiptap-markdown';

interface RichMarkdownInputProps {
  value: string;
  disabled: boolean;
  expanded: boolean;
  placeholder: string;
  slashMenuOpen: boolean;
  onChange: (markdown: string) => void;
  onSubmit: () => void;
  onSlashNav: (key: 'ArrowDown' | 'ArrowUp' | 'Tab') => void;
  onExitExpanded: () => void;
}

function getEditorMarkdown(editor: ReturnType<typeof useEditor>): string {
  if (!editor) return '';
  const storage = editor.storage as unknown as { markdown?: { getMarkdown?: () => string } };
  if (typeof storage.markdown?.getMarkdown === 'function') {
    return storage.markdown.getMarkdown();
  }
  return editor.getText();
}

export function RichMarkdownInput({
  value,
  disabled,
  expanded,
  placeholder,
  slashMenuOpen,
  onChange,
  onSubmit,
  onSlashNav,
  onExitExpanded,
}: RichMarkdownInputProps) {
  const expandedRef = useRef(expanded);
  const slashOpenRef = useRef(slashMenuOpen);
  const onSubmitRef = useRef(onSubmit);
  const onSlashNavRef = useRef(onSlashNav);
  const onExitRef = useRef(onExitExpanded);
  const onChangeRef = useRef(onChange);
  const lastEmittedRef = useRef(value);

  expandedRef.current = expanded;
  slashOpenRef.current = slashMenuOpen;
  onSubmitRef.current = onSubmit;
  onSlashNavRef.current = onSlashNav;
  onExitRef.current = onExitExpanded;
  onChangeRef.current = onChange;

  const editor = useEditor({
    editable: !disabled,
    extensions: [
      StarterKit.configure({
        heading: { levels: [1, 2, 3] },
      }),
      Placeholder.configure({ placeholder }),
      Markdown.configure({
        html: false,
        tightLists: true,
        bulletListMarker: '-',
        transformPastedText: true,
        transformCopiedText: true,
      }),
    ],
    content: value,
    editorProps: {
      attributes: {
        'aria-label': 'Message CrustAgent (Markdown supported)',
        class:
          'tiptap-composer focus:outline-none w-full min-h-[56px] px-1.5 py-1 text-[13.5px] leading-relaxed text-slate-100',
      },
      handleKeyDown: (view, event) => {
        if (event.isComposing || event.keyCode === 229) return false;

        if (event.key === 'Escape' && expandedRef.current) {
          event.preventDefault();
          onExitRef.current();
          return true;
        }
        if (
          slashOpenRef.current &&
          (event.key === 'ArrowDown' || event.key === 'ArrowUp' || event.key === 'Tab')
        ) {
          event.preventDefault();
          onSlashNavRef.current(event.key);
          return true;
        }
        if (event.key === 'Enter') {
          const mod = event.ctrlKey || event.metaKey;
          if (mod) {
            event.preventDefault();
            onSubmitRef.current();
            return true;
          }
          // In full-screen mode, Enter ALWAYS inserts a newline / continues list.
          if (expandedRef.current) return false;
          // Inside a code block or list item, let TipTap handle newline / continuation.
          const { $from } = view.state.selection;
          let insideStructured = false;
          for (let d = $from.depth; d > 0; d--) {
            const name = $from.node(d).type.name;
            if (name === 'codeBlock' || name === 'listItem') {
              insideStructured = true;
              break;
            }
          }
          if (event.shiftKey || insideStructured) return false;
          event.preventDefault();
          onSubmitRef.current();
          return true;
        }
        return false;
      },
    },
    onUpdate: ({ editor: ed }) => {
      const md = getEditorMarkdown(ed);
      lastEmittedRef.current = md;
      onChangeRef.current(md);
    },
  });

  useEffect(() => {
    if (!editor) return;
    editor.setEditable(!disabled);
  }, [editor, disabled]);

  useEffect(() => {
    if (!editor) return;
    if (value === lastEmittedRef.current) return;
    lastEmittedRef.current = value;
    editor.commands.setContent(value || '', { emitUpdate: false });
    if (value) {
      editor.commands.focus('end');
    }
  }, [editor, value]);

  return (
    <div
      className={
        expanded
          ? 'min-h-0 flex-1 overflow-y-auto px-2 py-1'
          : 'max-h-[40vh] min-h-[72px] overflow-y-auto'
      }
    >
      <EditorContent editor={editor} />
    </div>
  );
}
