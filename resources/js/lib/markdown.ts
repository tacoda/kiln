// A small, escape-first Markdown renderer for the file viewer's preview
// toggle. Everything is HTML-escaped before any markup is produced, so file
// content can never inject markup into the page.

function escapeHtml(text: string): string {
    return text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
}

function renderInline(text: string): string {
    let out = escapeHtml(text);

    // Inline code first so its contents are never re-processed.
    out = out.replace(/`([^`]+)`/g, (_match, code: string) => `<code>${code}</code>`);
    out = out.replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>');
    out = out.replace(/\*([^*]+)\*/g, '<em>$1</em>');
    out = out.replace(/\[([^\]]+)\]\(([^)\s]+)\)/g, '<a href="$2">$1</a>');

    return out;
}

export function renderMarkdown(source: string): string {
    const lines = source.replace(/\r\n/g, '\n').split('\n');
    const html: string[] = [];

    let paragraph: string[] = [];
    let list: string[] | null = null;
    let inCode = false;
    let code: string[] = [];

    const flushParagraph = () => {
        if (paragraph.length > 0) {
            html.push(`<p>${paragraph.map(renderInline).join('<br>')}</p>`);
            paragraph = [];
        }
    };

    const flushList = () => {
        if (list !== null) {
            html.push(`<ul>${list.map((item) => `<li>${renderInline(item)}</li>`).join('')}</ul>`);
            list = null;
        }
    };

    for (const line of lines) {
        if (line.trimStart().startsWith('```')) {
            if (inCode) {
                html.push(`<pre><code>${escapeHtml(code.join('\n'))}</code></pre>`);
                code = [];
                inCode = false;
            } else {
                flushParagraph();
                flushList();
                inCode = true;
                code = [];
            }
            continue;
        }

        if (inCode) {
            code.push(line);
            continue;
        }

        const heading = line.match(/^(#{1,6})\s+(.*)$/);
        if (heading) {
            flushParagraph();
            flushList();
            const level = heading[1].length;
            html.push(`<h${level}>${renderInline(heading[2])}</h${level}>`);
            continue;
        }

        if (/^\s*([-*+]|\d+\.)\s+/.test(line)) {
            flushParagraph();
            list ??= [];
            list.push(line.replace(/^\s*([-*+]|\d+\.)\s+/, ''));
            continue;
        }

        if (/^\s*>\s?/.test(line)) {
            flushParagraph();
            flushList();
            html.push(`<blockquote>${renderInline(line.replace(/^\s*>\s?/, ''))}</blockquote>`);
            continue;
        }

        if (/^\s*(-{3,}|\*{3,})\s*$/.test(line)) {
            flushParagraph();
            flushList();
            html.push('<hr>');
            continue;
        }

        if (line.trim() === '') {
            flushParagraph();
            flushList();
            continue;
        }

        flushList();
        paragraph.push(line);
    }

    if (inCode) {
        html.push(`<pre><code>${escapeHtml(code.join('\n'))}</code></pre>`);
    }
    flushParagraph();
    flushList();

    return html.join('\n');
}
