import type { Basket, BasketItem, OutputFormat } from '../types';

function xmlEscape(str: string): string {
  return str
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}

export function compileBasket(
  basket: Pick<Basket, 'prompt'>,
  items: BasketItem[],
  format: OutputFormat
): string {
  const norm = format.trim().toLowerCase();

  if (norm === 'xml') {
    const lines: string[] = ['<scrat_context>'];
    if (basket.prompt.trim()) {
      lines.push(`  <prompt>${xmlEscape(basket.prompt.trim())}</prompt>`);
    }
    lines.push('  <items>');
    let shotIdx = 0;
    for (const item of items) {
      if (item.itemType === 'screenshot') {
        shotIdx += 1;
        const cap = item.caption?.trim() ? item.caption.trim() : item.title;
        lines.push(`    <screenshot index="${shotIdx}" caption="${xmlEscape(cap)}" />`);
      } else if (item.itemType === 'file') {
        const fp = item.filePath || item.content;
        lines.push(
          `    <file path="${xmlEscape(fp)}" title="${xmlEscape(item.title)}">${xmlEscape(item.content.trim())}</file>`
        );
      } else if (item.itemType === 'ai_analysis') {
        const tag = item.sourceTag?.trim() || 'IA externe';
        lines.push(
          `    <ai_analysis source="${xmlEscape(tag)}" title="${xmlEscape(item.title)}">${xmlEscape(item.content.trim())}</ai_analysis>`
        );
      } else {
        lines.push(
          `    <item type="${xmlEscape(item.itemType)}" title="${xmlEscape(item.title)}">${xmlEscape(item.content.trim())}</item>`
        );
      }
    }
    lines.push('  </items>');
    lines.push('</scrat_context>');
    return lines.join('\n');
  }

  if (norm === 'json') {
    let shotIdx = 0;
    const jsonItems = items.map((item) => {
      if (item.itemType === 'screenshot') {
        shotIdx += 1;
        return {
          type: 'screenshot',
          index: shotIdx,
          caption: item.caption?.trim() || item.title,
        };
      }
      return {
        type: item.itemType,
        title: item.title,
        content: item.content,
        filePath: item.filePath,
        sourceTag: item.sourceTag,
      };
    });
    return JSON.stringify(
      {
        prompt: basket.prompt.trim(),
        items: jsonItems,
      },
      null,
      2
    );
  }

  if (norm === 'plain' || norm === 'text' || norm === 'texte brut') {
    const parts: string[] = [];
    if (basket.prompt.trim()) {
      parts.push(basket.prompt.trim());
    }
    let shotIdx = 0;
    for (const item of items) {
      if (item.itemType === 'screenshot') {
        shotIdx += 1;
        const cap = item.caption?.trim() ? item.caption.trim() : item.title;
        parts.push(`[Capture #${shotIdx} : ${cap}]`);
      } else {
        parts.push(`${item.title} :\n${item.content.trim()}`);
      }
    }
    return parts.join('\n\n').trim();
  }

  // Default Markdown (and custom format fallback for raw preview)
  const parts: string[] = [];
  if (basket.prompt.trim()) {
    parts.push(basket.prompt.trim());
  }
  if (items.length > 0) {
    parts.push('---');
  }
  let shotIdx = 0;
  for (const item of items) {
    if (item.itemType === 'screenshot') {
      shotIdx += 1;
      const cap = item.caption?.trim() ? item.caption.trim() : item.title;
      parts.push(`[Capture #${shotIdx} — ${cap}]`);
    } else if (item.itemType === 'code') {
      parts.push(`### ${item.title}\n\`\`\`\n${item.content.trim()}\n\`\`\``);
    } else if (item.itemType === 'ai_analysis') {
      const tag = item.sourceTag?.trim() ? item.sourceTag.trim() : 'IA externe';
      parts.push(`### ${item.title} (Source : ${tag})\n${item.content.trim()}`);
    } else if (item.itemType === 'file') {
      const fp = item.filePath || item.content;
      const extra =
        item.content.trim() && item.content.trim() !== fp.trim()
          ? `\n${item.content.trim()}`
          : '';
      parts.push(`### Fichier : \`${fp}\`${extra}`);
    } else {
      parts.push(`### ${item.title}\n${item.content.trim()}`);
    }
  }
  return parts.join('\n\n').trim();
}
