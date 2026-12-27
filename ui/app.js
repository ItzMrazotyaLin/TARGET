/* TARGET — local agent harness interface */
'use strict';

/* ------------------------------------------------------------------ icons */

const ICONS = {
  plus: '<path d="M8 3.5v9M3.5 8h9"/>',
  'folder-plus':
    '<path d="M2 4.5A1.5 1.5 0 0 1 3.5 3h2.2l1.3 1.6h5.5A1.5 1.5 0 0 1 14 6.1v5.4A1.5 1.5 0 0 1 12.5 13h-9A1.5 1.5 0 0 1 2 11.5z"/><path d="M8 7.4v3.2M6.4 9h3.2"/>',
  folder:
    '<path d="M2 4.5A1.5 1.5 0 0 1 3.5 3h2.2l1.3 1.6h5.5A1.5 1.5 0 0 1 14 6.1v5.4A1.5 1.5 0 0 1 12.5 13h-9A1.5 1.5 0 0 1 2 11.5z"/>',
  'chevron-down': '<path d="M4 6l4 4 4-4"/>',
  chat:
    '<path d="M3 3.5h10a1 1 0 0 1 1 1v6a1 1 0 0 1-1 1H7l-3.2 2.2V11.5H3a1 1 0 0 1-1-1v-6a1 1 0 0 1 1-1z"/>',
  files:
    '<path d="M4 2.5h5l3 3v8H4z"/><path d="M9 2.5v3h3"/>',
  settings:
    '<circle cx="8" cy="8" r="2.1"/><path d="M8 1.8v1.4M8 12.8v1.4M1.8 8h1.4M12.8 8h1.4M3.6 3.6l1 1M11.4 11.4l1 1M12.4 3.6l-1 1M4.6 11.4l-1 1"/>',
  menu: '<path d="M2.5 4.5h11M2.5 8h11M2.5 11.5h11"/>',
  stop: '<rect x="4.6" y="4.6" width="6.8" height="6.8" rx="1" fill="currentColor" stroke="none"/>',
  paperclip:
    '<path d="M10.8 4.6l-4.9 4.9a2 2 0 1 0 2.8 2.8l5-5a3.4 3.4 0 0 0-4.8-4.8l-5 5a4.8 4.8 0 0 0 6.8 6.8l4.4-4.4"/>',
  'arrow-up': '<path d="M8 13V3.5M4 7l4-3.5L12 7"/>',
  close: '<path d="M4 4l8 8M12 4l-8 8"/>',
  check: '<path d="M3 8.5l3.2 3L13 5"/>',
  trash:
    '<path d="M3 4.5h10M6.5 4.5V3h3v1.5M4.5 4.5l.7 8.5h5.6l.7-8.5"/>',
  copy:
    '<rect x="5" y="5" width="7.5" height="8" rx="1"/><path d="M10.5 5V3.5a1 1 0 0 0-1-1H4.5a1 1 0 0 0-1 1V10a1 1 0 0 0 1 1H5"/>',
  refresh: '<path d="M12.8 8a4.8 4.8 0 1 1-1.4-3.4"/><path d="M12.8 2.8v3h-3"/>',
  search: '<circle cx="7" cy="7" r="4"/><path d="M10 10l3.5 3.5"/>',
  file: '<path d="M4 2.5h5l3 3v8H4z"/><path d="M9 2.5v3h3"/>',
  'caret-right': '<path d="M6 4l4 4-4 4"/>',
  'caret-down': '<path d="M4 6l4 4 4-4"/>',
  terminal:
    '<rect x="2" y="3.5" width="12" height="9" rx="1.2"/><path d="M4.5 6.5l2 1.5-2 1.5M8 10h3.5"/>',
  edit: '<path d="M10.5 2.8l2.7 2.7L6 12.7l-3.2.5.5-3.2z"/>',
  eye:
    '<path d="M1.8 8S4 4 8 4s6.2 4 6.2 4S12 12 8 12 1.8 8 1.8 8z"/><circle cx="8" cy="8" r="1.8"/>',
  external:
    '<path d="M9 3h4v4M13 3L7.5 8.5"/><path d="M11 9.5V12a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1h2.5"/>',
  alert: '<path d="M8 2.8l6 10.4H2z"/><path d="M8 6.4v3M8 11.1v.3"/>',
  spark:
    '<path d="M8 2l1.3 4.2L13.5 7.5 9.3 8.8 8 13l-1.3-4.2L2.5 7.5l4.2-1.3z"/>',
  wrench:
    '<path d="M10.6 2.4a3.4 3.4 0 0 0-3.2 4.5L2.8 11.5a1.3 1.3 0 1 0 1.8 1.8l4.6-4.6a3.4 3.4 0 0 0 4.5-3.2l-2 2-1.6-1.6z"/>',
  code: '<path d="M5.5 5L2.5 8l3 3M10.5 5l3 3-3 3M9 3.5l-2 9"/>',
  'arrow-right': '<path d="M3 8h10M9 4l4 4-4 4"/>',
  'check-circle': '<circle cx="8" cy="8" r="5.6"/><path d="M5.4 8.2l1.8 1.8 3.5-3.6"/>',
  'x-circle': '<circle cx="8" cy="8" r="5.6"/><path d="M6 6l4 4M10 6l-4 4"/>',
  'folder-open':
    '<path d="M2 4.5A1.5 1.5 0 0 1 3.5 3h2.2l1.3 1.6h4.5A1.5 1.5 0 0 1 13 6.1V7"/><path d="M2.2 12.6l1.6-5h11l-1.6 5z"/>',
};

function icon(name, cls) {
  const inner = ICONS[name] || ICONS.file;
  return (
    '<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" ' +
    'stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"' +
    (cls ? ' class="' + cls + '"' : '') +
    '>' +
    inner +
    '</svg>'
  );
}

function hydrateIcons(root) {
  (root || document).querySelectorAll('[data-icon]').forEach((node) => {
    const name = node.getAttribute('data-icon');
    if (name && !node.dataset.hydrated) {
      node.innerHTML = icon(name);
      node.dataset.hydrated = '1';
    }
  });
}

/* --------------------------------------------------------------- utilities */

const $ = (selector, root) => (root || document).querySelector(selector);
const $$ = (selector, root) => Array.from((root || document).querySelectorAll(selector));

function el(tag, className, text) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined && text !== null) node.textContent = text;
  return node;
}

function clear(node) {
  while (node.firstChild) node.removeChild(node.firstChild);
}

function basename(path) {
  if (!path) return '';
  const parts = String(path).split(/[\\/]/).filter(Boolean);
  return parts.length ? parts[parts.length - 1] : path;
}

function dirname(path) {
  if (!path) return '';
  const index = Math.max(path.lastIndexOf('\\'), path.lastIndexOf('/'));
  return index > 0 ? path.slice(0, index) : path;
}

function formatTokens(value) {
  const number = Number(value) || 0;
  if (number >= 1_000_000) {
    return (number / 1_000_000).toFixed(number >= 10_000_000 ? 0 : 1).replace(/\.0$/, '') + 'M';
  }
  if (number >= 1_000) {
    return (number / 1_000).toFixed(number >= 100_000 ? 0 : 1).replace(/\.0$/, '') + 'k';
  }
  return String(number);
}

function formatBytes(value) {
  const number = Number(value) || 0;
  if (number >= 1_048_576) return (number / 1_048_576).toFixed(1) + ' МБ';
  if (number >= 1024) return Math.round(number / 1024) + ' КБ';
  return number + ' Б';
}

function formatClock(iso) {
  if (!iso) return '';
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return '';
  return date.toLocaleTimeString('ru-RU', { hour: '2-digit', minute: '2-digit' });
}

function formatRelative(iso) {
  if (!iso) return '';
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return '';
  const now = new Date();
  const sameDay =
    date.getFullYear() === now.getFullYear() &&
    date.getMonth() === now.getMonth() &&
    date.getDate() === now.getDate();
  if (sameDay) return formatClock(iso);
  return date.toLocaleDateString('ru-RU', { day: '2-digit', month: 'short' });
}

function escapeHtml(text) {
  return String(text == null ? '' : text)
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}

function shortText(text, limit) {
  const value = String(text == null ? '' : text).replace(/\s+/g, ' ').trim();
  if (value.length <= limit) return value;
  return value.slice(0, limit - 1) + '…';
}

function debounce(fn, delay) {
  let timer = null;
  return function debounced(...args) {
    clearTimeout(timer);
    timer = setTimeout(() => fn.apply(this, args), delay);
  };
}

/* -------------------------------------------------------------------- api */

async function api(path, options) {
  const opts = Object.assign({}, options || {});
  const init = { method: opts.method || 'GET', headers: {} };
  if (opts.body !== undefined) {
    init.headers['content-type'] = 'application/json';
    init.body = typeof opts.body === 'string' ? opts.body : JSON.stringify(opts.body);
  }
  const response = await fetch(path, init);
  const text = await response.text();
  let data = null;
  if (text) {
    try {
      data = JSON.parse(text);
    } catch (error) {
      data = { raw: text };
    }
  }
  if (!response.ok) {
    const message = (data && (data.error || data.raw)) || 'HTTP ' + response.status;
    throw new Error(message);
  }
  return data;
}

/* ------------------------------------------------------------------ state */

const state = {
  config: null,
  sessions: [],
  workspaces: [],
  session: null,
  view: 'chat',
  streaming: false,
  abort: null,
  attachments: [],
  collapsed: new Set(),
  tools: new Map(),
  approvals: new Map(),
  context: { used: 0, max: 0 },
  dataDir: '',
  version: '',
  files: {
    root: null,
    nodes: new Map(),
    selected: null,
    preview: null,
    loading: false,
  },
};

const codeCache = new Map();
let codeSeq = 0;
let toastTimer = null;
let turn = null;

/* --------------------------------------------------------------- markdown */

function cacheCode(code) {
  if (codeCache.size > 240) codeCache.clear();
  const id = 'c' + ++codeSeq;
  codeCache.set(id, code);
  return id;
}

function renderInline(text) {
  const codes = [];
  let out = String(text).replace(/`([^`\n]+)`/g, (match, code) => {
    codes.push(code);
    return '\u0000' + (codes.length - 1) + '\u0000';
  });
  out = out.replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>');
  out = out.replace(/(^|[\s(>])\*([^*\n]+)\*(?=[\s).,!?:;]|$)/g, '$1<em>$2</em>');
  out = out.replace(/~~([^~]+)~~/g, '<del>$1</del>');
  out = out.replace(
    /\[([^\]]+)\]\((https?:\/\/[^\s)]+)\)/g,
    '<a href="$2" target="_blank" rel="noopener noreferrer">$1</a>'
  );
  out = out.replace(/\u0000(\d+)\u0000/g, (match, index) => {
    const code = codes[Number(index)];
    return code === undefined ? '' : '<code>' + code + '</code>';
  });
  return out;
}

function isBlockStart(line) {
  return (
    /^\s*```/.test(line) ||
    /^#{1,6}\s+/.test(line) ||
    /^\s*>\s?/.test(line) ||
    /^\s*([-*+]|\d+\.)\s+/.test(line) ||
    /^\s*(---+|\*\*\*+|___+)\s*$/.test(line)
  );
}

function buildList(items, start, baseIndent) {
  const ordered = items[start].ordered;
  const tag = ordered ? 'ol' : 'ul';
  let html = '<' + tag + '>';
  let index = start;
  while (index < items.length) {
    const item = items[index];
    if (item.indent < baseIndent) break;
    if (item.indent > baseIndent) {
      const nested = buildList(items, index, item.indent);
      html = html.replace(/<\/li>$/, nested.html + '</li>');
      index = nested.next;
      continue;
    }
    if (item.ordered !== ordered) break;
    html += '<li>' + renderInline(item.text);
    const next = items[index + 1];
    if (next && next.indent > baseIndent) {
      const nested = buildList(items, index + 1, next.indent);
      html += nested.html;
      index = nested.next;
    } else {
      index += 1;
    }
    html += '</li>';
  }
  html += '</' + tag + '>';
  return { html, next: index };
}

function renderMarkdown(source, streaming) {
  const text = String(source == null ? '' : source).replace(/\r\n/g, '\n');
  const lines = text.split('\n');
  const out = [];
  let index = 0;

  while (index < lines.length) {
    const line = lines[index];

    if (/^\s*```/.test(line)) {
      const language = line.replace(/^\s*```/, '').trim().split(/\s+/)[0] || '';
      const code = [];
      index += 1;
      let closed = false;
      while (index < lines.length) {
        if (/^\s*```\s*$/.test(lines[index])) {
          closed = true;
          index += 1;
          break;
        }
        code.push(lines[index]);
        index += 1;
      }
      const value = code.join('\n');
      const id = cacheCode(value);
      const label = language ? escapeHtml(language) : 'код';
      out.push(
        '<div class="code-block' +
          (closed ? '' : ' streaming') +
          '"><div class="code-head"><span>' +
          label +
          '</span><button class="code-copy" data-copy="' +
          id +
          '">Копировать</button></div><pre><code>' +
          escapeHtml(value) +
          '</code></pre></div>'
      );
      continue;
    }

    if (!line.trim()) {
      index += 1;
      continue;
    }

    const heading = line.match(/^(#{1,6})\s+(.*)$/);
    if (heading) {
      const level = Math.min(heading[1].length + 1, 4);
      out.push('<h' + level + '>' + renderInline(escapeHtml(heading[2].trim())) + '</h' + level + '>');
      index += 1;
      continue;
    }

    if (/^\s*(---+|\*\*\*+|___+)\s*$/.test(line)) {
      out.push('<hr>');
      index += 1;
      continue;
    }

    if (/^\s*>\s?/.test(line)) {
      const quote = [];
      while (index < lines.length && /^\s*>\s?/.test(lines[index])) {
        quote.push(lines[index].replace(/^\s*>\s?/, ''));
        index += 1;
      }
      out.push('<blockquote>' + renderInline(escapeHtml(quote.join('\n'))).replace(/\n/g, '<br>') + '</blockquote>');
      continue;
    }

    if (/^\s*([-*+]|\d+\.)\s+/.test(line)) {
      const items = [];
      while (index < lines.length) {
        const match = lines[index].match(/^(\s*)([-*+]|\d+\.)\s+(.*)$/);
        if (!match) break;
        items.push({
          indent: match[1].replace(/\t/g, '  ').length,
          ordered: /\d/.test(match[2]),
          text: escapeHtml(match[3]),
        });
        index += 1;
      }
      if (items.length) {
        out.push(buildList(items, 0, items[0].indent).html);
      }
      continue;
    }

    const paragraph = [escapeHtml(line)];
    index += 1;
    while (
      index < lines.length &&
      lines[index].trim() &&
      !isBlockStart(lines[index])
    ) {
      paragraph.push(escapeHtml(lines[index]));
      index += 1;
    }
    out.push('<p>' + renderInline(paragraph.join('\n')).replace(/\n/g, '<br>') + '</p>');
  }

  let html = out.join('');
  if (streaming) html += '<span class="caret"></span>';
  return html;
}

/* ------------------------------------------------------------- dom helpers */

function messageHead(avatarText, author, iso) {
  const head = el('div', 'msg-head');
  const avatar = el('span', 'avatar', avatarText);
  const name = el('span', 'msg-author', author);
  const time = el('span', 'msg-time', formatClock(iso));
  head.append(avatar, name, time);
  return head;
}

function stripAttachments(content) {
  const marker = String(content || '').indexOf('<attached_files>');
  if (marker === -1) return String(content || '');
  return String(content || '').slice(0, marker).replace(/\s+$/, '');
}

function toolTitle(name) {
  const map = {
    list_files: 'Просмотр файлов',
    read_file: 'Чтение файла',
    search_text: 'Поиск по проекту',
    write_file: 'Запись файла',
    edit_file: 'Изменение файла',
    create_directory: 'Создание папки',
    run_command: 'Команда оболочки',
  };
  return map[name] || name;
}

function toolSummary(name, args) {
  if (!args || typeof args !== 'object') return '';
  if (args.path) return String(args.path);
  if (args.query) return String(args.query);
  if (args.command) return String(args.command);
  const first = Object.keys(args)[0];
  if (!first) return '';
  return shortText(JSON.stringify(args), 90);
}

/* ------------------------------------------------------------------ toast */

function toast(message, kind) {
  const node = $('#toast');
  if (!node) return;
  node.textContent = message;
  node.className = 'toast show' + (kind === 'error' ? ' error' : '');
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => {
    node.className = 'toast hidden';
  }, kind === 'error' ? 6000 : 3200);
}

/* -------------------------------------------------------------- lifecycle */

let introDone = false;
let bootDone = false;
let revealed = false;

document.addEventListener('DOMContentLoaded', () => {
  hydrateIcons(document);
  restoreSidebarState();
  bindGlobalEvents();
  startIntro();
  boot().catch((error) => {
    bootDone = true;
    introDone = true;
    maybeReveal();
    toast('Не удалось загрузить TARGET: ' + error.message, 'error');
  });
});

function startIntro() {
  const intro = $('#intro');
  const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  if (!intro || reduced) {
    introDone = true;
    maybeReveal();
    return;
  }
  setTimeout(() => intro.classList.add('rise'), 60);
  setTimeout(() => intro.classList.add('settle'), 1200);
  setTimeout(() => {
    introDone = true;
    maybeReveal();
  }, 1900);
}

function maybeReveal() {
  if (!introDone || !bootDone || revealed) return;
  revealed = true;
  document.body.classList.add('ready');
  const intro = $('#intro');
  if (intro) {
    intro.classList.add('out');
    setTimeout(() => intro.remove(), 650);
  }
  setTimeout(() => {
    const prompt = $('#prompt');
    if (prompt && state.session) prompt.focus();
  }, 320);
}

async function boot() {
  const data = await api('/api/bootstrap');
  state.config = data.config;
  state.sessions = data.sessions || [];
  state.workspaces = data.workspaces || [];
  state.dataDir = data.data_dir || '';
  state.version = data.version || '';
  applyTheme();

  renderSidebar();
  renderTopbar();
  renderModelMenu();

  if (state.sessions.length) {
    const first = state.sessions[0];
    try {
      await loadSession(first.id, { quiet: true });
    } catch (error) {
      toast('Не удалось открыть сессию: ' + error.message, 'error');
    }
  } else {
    renderChat();
  }

  bootDone = true;
  maybeReveal();
}

function resolveTheme() {
  const pref = state.config && state.config.theme;
  if (pref === 'light' || pref === 'dark') return pref;
  return window.matchMedia && window.matchMedia('(prefers-color-scheme: light)').matches
    ? 'light'
    : 'dark';
}

function applyTheme() {
  const resolved = resolveTheme();
  document.documentElement.dataset.theme = resolved;
  try {
    localStorage.setItem('target-theme', (state.config && state.config.theme) || 'system');
  } catch (_) {}
}

if (window.matchMedia) {
  const mq = window.matchMedia('(prefers-color-scheme: dark)');
  const onSystemThemeChange = () => {
    const pref = state.config && state.config.theme;
    if (pref !== 'light' && pref !== 'dark') applyTheme();
  };
  if (mq.addEventListener) mq.addEventListener('change', onSystemThemeChange);
  else if (mq.addListener) mq.addListener(onSystemThemeChange);
}

/* -------------------------------------------------------------- sidebar */

const SIDEBAR_KEY = 'target.sidebar.collapsed';

function restoreSidebarState() {
  let collapsed = false;
  try {
    collapsed = localStorage.getItem(SIDEBAR_KEY) === '1';
  } catch (error) {
    collapsed = false;
  }
  document.body.classList.toggle('sidebar-collapsed', collapsed);
  updateSidebarToggle();
}

function toggleSidebar() {
  const collapsed = document.body.classList.toggle('sidebar-collapsed');
  try {
    localStorage.setItem(SIDEBAR_KEY, collapsed ? '1' : '0');
  } catch (error) {
    /* ignore */
  }
  updateSidebarToggle();
}

function updateSidebarToggle() {
  const button = $('#sidebar-toggle');
  if (!button) return;
  const collapsed = document.body.classList.contains('sidebar-collapsed');
  button.title = collapsed ? 'Развернуть панель' : 'Свернуть панель';
  button.setAttribute('aria-label', button.title);
  button.setAttribute('aria-expanded', collapsed ? 'false' : 'true');
}

/* --------------------------------------------------------------- workspace */

function currentWorkspace() {
  return (
    (state.session && state.session.workspace) ||
    (state.config && state.config.last_workspace) ||
    ''
  );
}

async function pickDirectory() {
  try {
    const result = await api('/api/dialog/directory', { method: 'POST', body: {} });
    return result && result.path ? result.path : null;
  } catch (error) {
    toast('Не удалось открыть диалог: ' + error.message, 'error');
    return null;
  }
}

async function chooseProject() {
  const path = await pickDirectory();
  if (!path) return;
  await setWorkspace(path);
}

async function setWorkspace(path) {
  try {
    const payload = { path };
    if (state.session) payload.session_id = state.session.id;
    const result = await api('/api/workspace', { method: 'POST', body: payload });
    if (state.config) {
      state.config.last_workspace = result.workspace;
      const recent = Array.isArray(state.config.recent_workspaces) ? state.config.recent_workspaces : [];
      state.config.recent_workspaces = [result.workspace, ...recent.filter((item) => item !== result.workspace)].slice(0, 12);
    }
    state.workspaces = result.workspaces || state.workspaces || [];
    if (result.workspace && !state.workspaces.includes(result.workspace)) {
      state.workspaces.unshift(result.workspace);
    }
    if (state.session) {
      state.session.workspace = result.workspace;
      resetFiles();
    }
    renderSidebar();
    renderTopbar();
    updateComposer();
    toast('Папка: ' + basename(result.workspace));
  } catch (error) {
    toast(error.message, 'error');
  }
}

async function chooseProject() {
  const path = await pickDirectory();
  if (!path) return;
  await setWorkspace(path);
}

async function setWorkspace(path) {
  try {
    const payload = { path };
    if (state.session) payload.session_id = state.session.id;
    const result = await api('/api/workspace', { method: 'POST', body: payload });
    if (state.config) state.config.last_workspace = result.workspace;
    state.workspaces = result.workspaces || state.workspaces;
    if (state.session) {
      state.session.workspace = result.workspace;
      resetFiles();
    }
    renderSidebar();
    renderTopbar();
    updateComposer();
    toast('Проект: ' + basename(result.workspace));
  } catch (error) {
    toast(error.message, 'error');
  }
}

function openWorkspaceMenu(anchor) {
  closeFloatingMenus();
  const menu = el('div', 'model-menu ws-menu');
  const list = Array.from(new Set((state.workspaces || []).filter(Boolean)));
  if (list.length) {
    const group = el('div', 'model-group');
    group.append(el('div', 'model-group-name', 'Проекты'));
    list.forEach((path) => {
      const item = el('button', 'model-item');
      const name = el('span', 'model-item-name', basename(path) || path);
      const full = el('span', 'model-item-ctx', shortText(path, 36));
      item.append(name, full);
      if (path === currentWorkspace()) item.classList.add('active');
      item.addEventListener('click', () => {
        closeFloatingMenus();
        if (path !== currentWorkspace()) setWorkspace(path);
      });
      group.append(item);
    });
    menu.append(group);
  } else {
    const empty = el('div', 'model-empty');
    empty.textContent = 'Проектов пока нет.';
    menu.append(empty);
  }
  const choose = el('button', 'model-manage');
  choose.innerHTML = '<span>Добавить папку…</span>';
  choose.addEventListener('click', () => {
    closeFloatingMenus();
    chooseProject();
  });
  menu.append(choose);

  const rect = anchor.getBoundingClientRect();
  menu.style.position = 'fixed';
  menu.style.left = Math.round(rect.left) + 'px';
  menu.style.top = Math.round(rect.bottom + 6) + 'px';
  menu.style.width = Math.max(Math.round(rect.width), 340) + 'px';
  menu.style.maxHeight = '360px';
  menu.style.overflowY = 'auto';
  menu.dataset.floating = '1';
  document.body.append(menu);
}

function projectGroups() {
  const groups = new Map();
  (state.sessions || []).forEach((session) => {
    const workspace = session.workspace || 'Без проекта';
    if (!groups.has(workspace)) groups.set(workspace, []);
    groups.get(workspace).push(session);
  });
  (state.workspaces || []).forEach((workspace) => {
    if (!groups.has(workspace)) groups.set(workspace, []);
  });
  return groups;
}

function renderSidebar() {
  const list = $('#project-list');
  if (!list) return;
  clear(list);

  const groups = projectGroups();
  if (!groups.size) {
    const empty = el('div', 'side-empty');
    empty.textContent =
      'Проектов пока нет. Выберите папку — агент будет работать только внутри неё.';
    list.append(empty);
    return;
  }

  groups.forEach((sessions, workspace) => {
    const group = el('div', 'project-group');
    const head = el('div', 'project-head');
    const collapsed = state.collapsed.has(workspace);
    const caret = el('span', 'project-caret');
    caret.innerHTML = icon(collapsed ? 'caret-right' : 'caret-down');
    const folder = el('span', 'project-folder');
    folder.innerHTML = icon('folder');
    const name = el('span', 'project-name', basename(workspace) || workspace);
    name.title = workspace;
    const add = el('button', 'icon-btn small project-add');
    add.title = 'Новая сессия в этом проекте';
    add.setAttribute('aria-label', 'Новая сессия в этом проекте');
    add.innerHTML = icon('plus');
    add.addEventListener('click', (event) => {
      event.stopPropagation();
      newSession(workspace);
    });

    const removeProject = el('button', 'icon-btn small project-remove');
    removeProject.title = 'Удалить проект';
    removeProject.setAttribute('aria-label', 'Удалить проект');
    removeProject.innerHTML = icon('trash');
    removeProject.addEventListener('click', (event) => {
      event.stopPropagation();
      deleteWorkspace(workspace, sessions.length);
    });

    head.append(caret, folder, name, add, removeProject);
    head.addEventListener('click', () => {
      if (state.collapsed.has(workspace)) state.collapsed.delete(workspace);
      else state.collapsed.add(workspace);
      renderSidebar();
    });
    group.append(head);

    if (!collapsed) {
      const box = el('div', 'project-sessions');
      if (!sessions.length) {
        box.append(el('div', 'side-empty', 'Сессий пока нет'));
      }
      sessions.forEach((session) => {
        const row = el('div', 'session-row');
        if (state.session && state.session.id === session.id) row.classList.add('active');
        const title = el('span', 'session-title', session.title || 'Новая сессия');
        title.title = session.title || '';
        const meta = el('span', 'session-meta');
        meta.append(el('span', null, formatRelative(session.updated_at)));
        if (session.model_id) {
          meta.append(el('span', 'session-model', shortModelName(session.model_id)));
        }
        const remove = el('button', 'icon-btn session-delete');
        remove.title = 'Удалить сессию';
        remove.setAttribute('aria-label', 'Удалить сессию');
        remove.innerHTML = icon('trash');
        remove.addEventListener('click', (event) => {
          event.stopPropagation();
          deleteSession(session);
        });
        row.append(title, meta, remove);
        row.addEventListener('click', () => {
          if (state.session && state.session.id === session.id) return;
          loadSession(session.id);
        });
        box.append(row);
      });
      group.append(box);
    }
    list.append(group);
  });
}

function shortModelName(id) {
  if (!id) return '';
  const parts = String(id).split('/');
  return parts[parts.length - 1];
}

async function refreshSessions() {
  try {
    const data = await api('/api/sessions');
    state.sessions = data.sessions || [];
    renderSidebar();
  } catch (error) {
    /* silent */
  }
}

async function newSession(workspace) {
  if (state.streaming) {
    toast('Дождитесь завершения текущего ответа.');
    return;
  }
  let target = workspace || currentWorkspace();
  if (!target) {
    target = await pickDirectory();
    if (!target) return;
  }
  try {
    const payload = { workspace: target };
    if (state.config && state.config.active_provider) {
      payload.provider_id = state.config.active_provider;
    }
    if (state.config && state.config.active_model) {
      payload.model_id = state.config.active_model;
    }
    const data = await api('/api/sessions', { method: 'POST', body: payload });
    state.session = data.session;
    if (state.config) state.config.last_workspace = target;
    resetFiles();
    await refreshSessions();
    renderTopbar();
    renderChat();
    updateComposer();
    showView('chat');
    const prompt = $('#prompt');
    if (prompt) prompt.focus();
  } catch (error) {
    toast(error.message, 'error');
  }
}

async function loadSession(id, options) {
  const opts = options || {};
  if (state.streaming && !opts.force) {
    toast('Дождитесь завершения текущего ответа.');
    return;
  }
  try {
    const data = await api('/api/sessions/' + encodeURIComponent(id));
    state.session = data.session;
    state.attachments = [];
    state.tools.clear();
    state.approvals.clear();
    resetFiles();
    updateContext(state.session.context_used, state.session.context_max);
    renderSidebar();
    renderTopbar();
    renderChat();
    updateComposer();
    if (!opts.quiet) showView('chat');
  } catch (error) {
    toast('Не удалось открыть сессию: ' + error.message, 'error');
  }
}

async function deleteSession(session) {
  const ok = await confirmDialog(
    'Удалить сессию?',
    'История «' + (session.title || 'Без названия') + '» будет удалена без возможности восстановления.',
    'Удалить'
  );
  if (!ok) return;
  try {
    await api('/api/sessions/' + encodeURIComponent(session.id), { method: 'DELETE' });
    const wasActive = state.session && state.session.id === session.id;
    if (wasActive) {
      state.session = null;
      state.context = { used: 0, max: 0 };
    }
    await refreshSessions();
    if (wasActive) {
      renderChat();
      renderTopbar();
      updateComposer();
    }
    toast('Чат удалён');
  } catch (error) {
    toast(error.message, 'error');
  }
}

async function deleteWorkspace(workspace, sessionCount) {
  const name = basename(workspace) || workspace;
  const countText = sessionCount ? ` и чаты (${sessionCount})` : '';
  const ok = await confirmDialog(
    'Удалить проект?',
    `Проект "${name}" будет удалён из списка${countText}. Файлы на диске не будут удалены.`,
    'Удалить'
  );
  if (!ok) return;
  try {
    const result = await api('/api/workspace', { method: 'DELETE', body: { path: workspace } });
    if (state.config) {
      state.config.last_workspace = result.workspaces && result.workspaces[0] ? result.workspaces[0] : null;
      state.config.recent_workspaces = result.workspaces || [];
    }
    state.workspaces = result.workspaces || [];

    const activeWorkspace = state.session ? state.session.workspace : null;
    if (activeWorkspace === workspace) {
      state.session = null;
      state.context = { used: 0, max: 0 };
    }
    await refreshSessions();
    if (!state.session) {
      renderChat();
      renderTopbar();
      updateComposer();
    } else {
      renderSidebar();
      renderTopbar();
    }
    toast('Проект удалён из списка');
  } catch (error) {
    toast(error.message, 'error');
  }
}

/* ----------------------------------------------------------------- topbar */

function currentModel() {
  const config = state.config;
  if (!config || !config.providers || !config.providers.length) return null;
  const providerId =
    (state.session && state.session.provider_id) || config.active_provider;
  let provider =
    config.providers.find((item) => item.id === providerId) || config.providers[0];
  if (!provider) return null;
  const modelId = (state.session && state.session.model_id) || config.active_model;
  const model =
    provider.models.find((item) => item.id === modelId) ||
    provider.models[0] ||
    null;
  return { provider, model };
}

function renderTopbar() {
  const workspace = currentWorkspace();
  const name = $('#workspace-name');
  const path = $('#workspace-path');
  if (name) name.textContent = workspace ? basename(workspace) : 'Выберите проект';
  if (path) {
    path.textContent = workspace ? workspace : 'Папка не выбрана';
    path.title = workspace || '';
  }

  const button = $('#model-button');
  if (button) {
    const active = currentModel();
    const nameNode = $('.model-name', button);
    const providerNode = $('.model-provider', button);
    if (active && active.model) {
      nameNode.textContent = active.model.name || active.model.id;
      nameNode.title = active.model.id;
      providerNode.textContent = active.provider.name;
      button.disabled = false;
    } else {
      nameNode.textContent = 'Модель не выбрана';
      nameNode.title = '';
      providerNode.textContent = state.config && state.config.providers.length ? '' : 'нет провайдеров';
    }
  }

  const composerModel = $('#composer-model');
  if (composerModel) {
    const active = currentModel();
    composerModel.textContent = active && active.model ? active.model.id : '';
  }

  updateContext(
    state.context.used,
    state.context.max ||
      (state.session && state.session.context_max) ||
      0
  );
  updateComposer();
  updateSidebarToggle();
}

function updateContext(used, max) {
  const safeMax = Number(max) || 0;
  const safeUsed = Number(used) || 0;
  state.context.used = safeUsed;
  state.context.max = safeMax;

  const meter = $('#context-meter');
  const text = $('#context-text');
  const fill = $('#context-fill');
  if (!meter || !text || !fill) return;

  if (!safeMax) {
    text.textContent = '—';
    fill.style.width = '0%';
    meter.classList.remove('warn', 'danger');
    return;
  }
  const ratio = Math.max(0, Math.min(1.4, safeUsed / safeMax));
  const percent = Math.round(ratio * 100);
  text.textContent = formatTokens(safeUsed) + ' / ' + formatTokens(safeMax) + ' · ' + percent + '%';
  fill.style.width = Math.min(100, ratio * 100) + '%';
  meter.classList.toggle('warn', percent >= 70 && percent < 90);
  meter.classList.toggle('danger', percent >= 90);
  meter.title = 'Контекст: ' + percent + '% · ' + safeUsed + ' из ' + safeMax + ' токенов';
}

function renderModelMenu() {
  const menu = $('#model-menu');
  if (!menu) return;
  clear(menu);
  const config = state.config;
  if (!config || !config.providers.length) {
    const empty = el('div', 'model-empty');
    empty.textContent = 'Провайдеры не настроены. Добавьте endpoint и модель, чтобы начать.';
    menu.append(empty);
  } else {
    const active = currentModel();
    config.providers.forEach((provider) => {
      if (!provider.models.length) return;
      const group = el('div', 'model-group');
      group.append(el('div', 'model-group-name', provider.name));
      provider.models.forEach((model) => {
        const item = el('button', 'model-item');
        const isActive =
          active &&
          active.provider.id === provider.id &&
          active.model &&
          active.model.id === model.id;
        if (isActive) item.classList.add('active');
        const label = el('span', 'model-item-name', model.name || model.id);
        label.title = model.id;
        const context = el('span', 'model-item-ctx', formatTokens(model.context));
        item.append(label, context);
        if (isActive) {
          const check = el('span', 'model-item-check');
          check.innerHTML = icon('check');
          item.append(check);
        }
        item.addEventListener('click', () => {
          closeFloatingMenus();
          const picker = $('#model-menu');
          if (picker) picker.classList.add('hidden');
          selectModel(provider.id, model.id);
        });
        group.append(item);
      });
      menu.append(group);
    });
  }
  const manage = el('button', 'model-manage');
  manage.innerHTML = '<span>Управление моделями</span>';
  manage.addEventListener('click', () => {
    closeFloatingMenus();
    const picker = $('#model-menu');
    if (picker) picker.classList.add('hidden');
    showView('settings');
  });
  menu.append(manage);
}

async function selectModel(providerId, modelId) {
  try {
    const payload = { provider_id: providerId, model_id: modelId };
    if (state.session) payload.session_id = state.session.id;
    const result = await api('/api/models/select', { method: 'POST', body: payload });
    if (state.config) {
      state.config.active_provider = providerId;
      state.config.active_model = modelId;
    }
    if (state.session) {
      state.session.provider_id = providerId;
      state.session.model_id = modelId;
      if (result && result.context_max) {
        state.session.context_max = result.context_max;
        state.context.max = result.context_max;
      }
    }
    renderTopbar();
    renderModelMenu();
    if (state.view === 'settings') renderSettings();
    const active = currentModel();
    toast('Модель: ' + (active && active.model ? active.model.id : modelId));
  } catch (error) {
    toast(error.message, 'error');
  }
}

/* ------------------------------------------------------------------ views */

function showView(view) {
  state.view = view;
  $$('.view').forEach((node) => node.classList.add('hidden'));
  const target = $('#view-' + view);
  if (target) target.classList.remove('hidden');
  $$('.nav-item').forEach((node) => {
    node.classList.toggle('active', node.dataset.view === view);
  });
  document.body.classList.remove('sidebar-open');
  if (view === 'settings') renderSettings();
  if (view === 'files') ensureFiles();
  if (view === 'chat') updateComposer();
}

/* ----------------------------------------------------------------- events */

function bindGlobalEvents() {
  $('#new-session').addEventListener('click', () => newSession());
  $('#pick-project').addEventListener('click', chooseProject);
  $('#workspace-chip').addEventListener('click', (event) => {
    event.stopPropagation();
    openWorkspaceMenu(event.currentTarget);
  });

  $('#model-button').addEventListener('click', (event) => {
    event.stopPropagation();
    const menu = $('#model-menu');
    const willOpen = menu.classList.contains('hidden');
    closeFloatingMenus();
    if (willOpen) {
      menu.classList.remove('hidden');
      menu.dataset.floating = 'open';
    }
  });

  $$('.nav-item').forEach((node) => {
    node.addEventListener('click', () => showView(node.dataset.view));
  });

  const sidebarToggle = $('#sidebar-toggle');
  if (sidebarToggle) {
    sidebarToggle.addEventListener('click', () => {
      const isMobile = window.matchMedia('(max-width: 860px)').matches;
      if (isMobile) {
        document.body.classList.toggle('sidebar-open');
      } else {
        toggleSidebar();
      }
    });
  }

  $('#send').addEventListener('click', () => submitPrompt());
  $('#attach').addEventListener('click', attachFiles);
  $('#stop-button').addEventListener('click', stopStream);

  const prompt = $('#prompt');
  prompt.addEventListener('input', () => {
    autosizePrompt();
    updateComposer();
  });
  prompt.addEventListener('keydown', (event) => {
    if (event.key === 'Enter' && !event.shiftKey) {
      event.preventDefault();
      submitPrompt();
    }
  });

  document.addEventListener('click', (event) => {
    if (event.target.closest('.model-picker')) return;
    if (event.target.closest('.ws-menu')) return;
    closeFloatingMenus();
    const picker = $('#model-menu');
    if (picker) picker.classList.add('hidden');
  });

  document.addEventListener('keydown', (event) => {
    if (event.key === 'Escape') {
      closeFloatingMenus();
      const picker = $('#model-menu');
      if (picker) picker.classList.add('hidden');
      closeModal();
    }
  });

  $('#messages').addEventListener('click', (event) => {
    const copy = event.target.closest('[data-copy]');
    if (copy) {
      const value = codeCache.get(copy.dataset.copy);
      if (value !== undefined) {
        navigator.clipboard.writeText(value).then(
          () => {
            copy.textContent = 'Скопировано';
            setTimeout(() => {
              copy.textContent = 'Копировать';
            }, 1500);
          },
          () => toast('Буфер обмена недоступен', 'error')
        );
      }
    }
  });

  window.addEventListener('resize', closeFloatingMenus);
}

function closeFloatingMenus() {
  $$('[data-floating="1"]').forEach((node) => node.remove());
}

/* ------------------------------------------------------------------- chat */

const messagesEl = () => $('#messages');

function isNearBottom() {
  const node = messagesEl();
  if (!node) return true;
  return node.scrollHeight - node.scrollTop - node.clientHeight < 140;
}

function scrollToBottom(force) {
  const node = messagesEl();
  if (!node) return;
  if (force || isNearBottom()) {
    node.scrollTop = node.scrollHeight;
  }
}

function removeTyping() {
  $$('.typing-indicator').forEach((node) => node.remove());
}

function showTyping() {
  removeTyping();
  const node = el('div', 'chat-notice typing-indicator');
  node.innerHTML = '<span class="typing-dots"><i></i><i></i><i></i></span><span>Модель обрабатывает запрос</span>';
  messagesEl().append(node);
  scrollToBottom(true);
}

function renderChat() {
  const box = messagesEl();
  if (!box) return;
  clear(box);
  state.tools.clear();
  state.approvals.clear();

  const config = state.config;
  if (!config || !config.providers || !config.providers.length) {
    box.append(
      emptyPanel(
        'T',
        'Приветствуем в TARGET',
        'Перед началом подключите свою LLM. Target работает со всеми провайдерами - добавьте адрес и ключ, затем выберите модель.',
        'Настроить провайдеров',
        () => showView('settings')
      )
    );
    updateContext(0, 0);
    return;
  }

  if (!state.session) {
    const hasChats = state.sessions && state.sessions.length > 0;
    const panel = el('div', 'empty-panel');
    const mark = el('div', 'empty-mark', 'T');
    const title = el('h2', null, hasChats ? 'Добро пожаловать' : 'Начните первый диалог');
    const text = el(
      'p',
      null,
      hasChats
        ? 'Выберите чат слева или создайте новый. После этого можно сразу отправлять первое сообщение.'
        : 'Провайдер уже подключён. Создайте чат и отправьте первое сообщение — агент поможет с задачей в выбранной папке проекта.'
    );
    const row = el('div', 'empty-actions');
    const createBtn = el('button', 'btn primary', 'Новый чат');
    createBtn.addEventListener('click', () => newSession());
    const choose = el('button', 'btn', 'Выбрать проект');
    choose.addEventListener('click', chooseProject);
    row.append(createBtn, choose);
    panel.append(mark, title, text, row);
    box.append(panel);
    updateContext(0, 0);
    return;
  }

  updateContext(state.session.context_used, state.session.context_max);

  const messages = state.session.messages || [];
  if (!messages.length) {
    box.append(sessionEmpty());
    return;
  }
  renderStoredMessages(messages);
  requestAnimationFrame(() => scrollToBottom(true));
}

function emptyPanel(mark, title, text, actionLabel, action) {
  const panel = el('div', 'empty-panel');
  panel.append(el('div', 'empty-mark', mark), el('h2', null, title), el('p', null, text));
  const button = el('button', 'btn primary', actionLabel);
  button.addEventListener('click', action);
  panel.append(button);
  return panel;
}

function sessionEmpty() {
  const box = el('div', 'session-empty');
  box.append(el('div', 'session-empty-mark', 'TARGET'));
  box.append(el('p', null, 'Опишите задачу — агент прочитает проект, предложит изменения и выполнит команды.'));
  box.append(el('p', null, 'Рабочая папка: '));
  const path = el('code', null, currentWorkspace());
  box.append(path);
  const hints = el('div', 'hints');
  [
    'Разберись в структуре проекта и объясни, как он устроен',
    'Найди ошибку в сборке и исправь её',
    'Добавь новую функцию и запусти тесты',
  ].forEach((text) => {
    const row = el('div', 'hint-row');
    row.append(el('span', 'hint-dot'), el('span', null, text));
    hints.append(row);
  });
  box.append(hints);
  return box;
}

function appendUserMessage(content, attachments, iso, id) {
  const wrap = el('div', 'msg msg-user');
  if (id) wrap.dataset.msgId = id;
  const head = messageHead('В', 'Вы', iso);
  const bubble = el('div', 'msg-bubble');
  bubble.style.whiteSpace = 'pre-wrap';
  bubble.textContent = stripAttachments(content);
  wrap.append(head, bubble);
  if (attachments && attachments.length) {
    const list = el('div', 'msg-attachments');
    attachments.forEach((name) => {
      const chip = el('span', 'attachment');
      const label = el('span', 'attachment-name', name);
      chip.append(icon('paperclip', 'attachment-icon'), label);
      list.append(chip);
    });
    wrap.append(list);
  }
  messagesEl().append(wrap);
  scrollToBottom();
  return wrap;
}

function createAssistantMessage(options) {
  const opts = options || {};
  const wrap = el('div', 'msg msg-assistant');
  const head = messageHead('T', 'TARGET', opts.iso || new Date().toISOString());
  const stateLabel = el('span', 'msg-state');
  head.append(stateLabel);

  const reasoning = el('details', 'reasoning hidden');
  reasoning.append(el('summary', null, 'Размышления'));
  const reasoningPre = el('pre');
  reasoning.append(reasoningPre);

  const body = el('div', 'msg-body');
  wrap.append(head, reasoning, body);
  messagesEl().append(wrap);
  scrollToBottom();
  return { wrap, head, body, reasoning, reasoningPre, stateLabel };
}

function appendAssistantMessage(content, reasoning, iso, id) {
  const node = createAssistantMessage({ iso });
  if (id) node.wrap.dataset.msgId = id;
  if (reasoning && reasoning.trim()) {
    node.reasoning.classList.remove('hidden');
    node.reasoningPre.textContent = reasoning;
  }
  node.body.innerHTML = renderMarkdown(content || '');
  return node;
}

function appendToolCard(data) {
  const wrap = el('div', 'tool-card');
  const ok = data.ok;
  const status = ok === undefined ? 'running' : ok ? 'ok' : 'failed';
  wrap.classList.add(status);
  if (data.id) wrap.dataset.toolId = data.id;

  const head = el('button', 'tool-head');
  const iconNode = el('span', 'tool-icon');
  iconNode.innerHTML = icon(data.name === 'run_command' ? 'terminal' : 'wrench');
  const name = el('span', 'tool-name', data.name || 'tool');
  const summary = el('span', 'tool-summary', toolSummary(data.name, data.args));
  summary.title = data.args ? JSON.stringify(data.args) : '';
  const statusNode = el('span', 'tool-status');
  statusNode.append(el('span', 'dot'), el('span', 'status-text', statusText(status, data.duration_ms)));
  head.append(iconNode, name, summary, statusNode);

  const body = el('div', 'tool-body hidden');
  const output = el('pre', 'tool-output', data.output || '');
  body.append(output);

  head.addEventListener('click', () => body.classList.toggle('hidden'));
  wrap.append(head, body);
  messagesEl().append(wrap);

  if (status === 'failed' && data.output) body.classList.remove('hidden');
  scrollToBottom();
  return { wrap, statusNode, output, body, summary, name };
}

function statusText(status, duration) {
  if (status === 'running') return 'выполняется';
  const time = duration !== undefined ? ' · ' + duration + ' мс' : '';
  return status === 'ok' ? 'готово' + time : 'ошибка' + time;
}

function appendApprovalCard(event) {
  const card = el('div', 'approval');
  const head = el('div', 'approval-head');
  head.append(el('span', 'approval-kicker', 'Требуется разрешение'));
  head.append(el('span', 'approval-tool', event.tool || ''));
  const title = el('div', 'approval-title', event.title || 'Действие агента');
  const detail = el('pre', 'approval-detail', event.detail || '');
  const actions = el('div', 'approval-actions');

  const allow = el('button', 'btn primary', 'Разрешить');
  const always = el('button', 'btn', 'Разрешать всегда');
  const deny = el('button', 'btn ghost danger-text', 'Отклонить');
  actions.append(allow, always, deny);
  card.append(head, title, detail, actions);
  messagesEl().append(card);
  scrollToBottom(true);
  state.approvals.set(event.id, card);

  const resolve = async (decision) => {
    [allow, always, deny].forEach((button) => (button.disabled = true));
    try {
      await api('/api/approvals/' + encodeURIComponent(event.id), {
        method: 'POST',
        body: { decision },
      });
      card.classList.add('resolved');
      const labels = { allow: 'Разрешено', always: 'Разрешено всегда', deny: 'Отклонено' };
      const result = el('div', 'approval-result', labels[decision] || 'Готово');
      actions.replaceChildren(result);
      if (decision === 'deny') result.classList.add('danger-text');
    } catch (error) {
      toast(error.message, 'error');
      [allow, always, deny].forEach((button) => (button.disabled = false));
    }
  };
  allow.addEventListener('click', () => resolve('allow'));
  always.addEventListener('click', () => resolve('always'));
  deny.addEventListener('click', () => resolve('deny'));
  return card;
}

function appendNotice(text, kind) {
  const node = el('div', kind === 'error' ? 'chat-error' : 'chat-notice', text);
  messagesEl().append(node);
  scrollToBottom();
  return node;
}

function renderStoredMessages(messages) {
  messages.forEach((message) => {
    if (message.role === 'user') {
      appendUserMessage(
        message.content,
        message.meta && message.meta.attachments,
        message.created_at,
        message.id
      );
      return;
    }
    if (message.role === 'assistant') {
      const reasoning = message.meta && message.meta.reasoning;
      if ((message.content && message.content.trim()) || (reasoning && reasoning.trim())) {
        appendAssistantMessage(message.content, reasoning, message.created_at, message.id);
      }
      return;
    }
    if (message.role === 'tool') {
      const meta = message.meta || {};
      appendToolCard({
        id: message.tool_call_id || message.id,
        name: meta.tool || 'tool',
        args: meta.args,
        ok: meta.ok !== false,
        output: message.content,
        duration_ms: meta.duration_ms,
      });
    }
  });
}

/* -------------------------------------------------------------- live turn */

function beginTurn() {
  turn = {
    assistant: null,
    text: '',
    reasoning: '',
    raf: null,
    sawDone: false,
    lastUserText: '',
  };
}

function ensureAssistant() {
  if (!turn.assistant) {
    turn.assistant = createAssistantMessage({});
    turn.assistant.stateLabel.textContent = 'печатает';
  }
  return turn.assistant;
}

function scheduleAssistantRender() {
  if (!turn || turn.raf) return;
  turn.raf = requestAnimationFrame(() => {
    if (!turn) return;
    turn.raf = null;
    const node = turn.assistant;
    if (!node) return;
    node.body.innerHTML = renderMarkdown(turn.text, true);
    scrollToBottom();
  });
}

function handleEvent(event) {
  switch (event.type) {
    case 'user_message': {
      const message = event.message || {};
      appendUserMessage(
        message.content,
        message.meta && message.meta.attachments,
        message.created_at,
        message.id
      );
      break;
    }
    case 'turn_start': {
      if (event.step > 0) removeTyping();
      break;
    }
    case 'delta': {
      removeTyping();
      ensureAssistant();
      turn.text += event.text || '';
      scheduleAssistantRender();
      break;
    }
    case 'reasoning': {
      removeTyping();
      const node = ensureAssistant();
      turn.reasoning += event.text || '';
      node.reasoning.classList.remove('hidden');
      node.reasoningPre.textContent = turn.reasoning;
      break;
    }
    case 'assistant_done': {
      removeTyping();
      const message = event.message || {};
      const content = message.content || turn.text;
      const reasoning =
        (message.meta && message.meta.reasoning) || turn.reasoning || '';
      let node = turn.assistant;
      if (!node && ((content && content.trim()) || (reasoning && reasoning.trim()))) {
        node = createAssistantMessage({ iso: message.created_at });
      }
      if (node) {
        if (turn.raf) cancelAnimationFrame(turn.raf);
        turn.raf = null;
        if (reasoning && reasoning.trim()) {
          node.reasoning.classList.remove('hidden');
          node.reasoningPre.textContent = reasoning;
        }
        node.body.innerHTML = renderMarkdown(content || '');
        node.stateLabel.textContent = '';
        if (message.id) node.wrap.dataset.msgId = message.id;
      }
      turn.assistant = null;
      turn.text = '';
      turn.reasoning = '';
      break;
    }
    case 'tool_start': {
      removeTyping();
      const card = appendToolCard({
        id: event.id,
        name: event.name,
        args: event.args,
        ok: undefined,
        output: '',
      });
      state.tools.set(event.id, card);
      break;
    }
    case 'tool_end': {
      const card = state.tools.get(event.id);
      if (card) {
        card.wrap.classList.remove('running');
        card.wrap.classList.add(event.ok ? 'ok' : 'failed');
        card.statusNode.replaceChildren(
          el('span', 'dot'),
          el('span', 'status-text', statusText(event.ok ? 'ok' : 'failed', event.duration_ms))
        );
        card.output.textContent = event.output || '';
        if (!event.ok && event.output) card.body.classList.remove('hidden');
      } else {
        appendToolCard({
          id: event.id,
          name: event.name,
          ok: event.ok,
          output: event.output,
          duration_ms: event.duration_ms,
        });
      }
      scrollToBottom();
      break;
    }
    case 'approval': {
      appendApprovalCard(event);
      break;
    }
    case 'usage': {
      updateContext(event.context_used, event.context_max);
      break;
    }
    case 'done': {
      removeTyping();
      if (turn) {
        turn.sawDone = true;
        if (turn.assistant) {
          turn.assistant.stateLabel.textContent = '';
        }
      }
      if (state.session && event.session) {
        Object.assign(state.session, event.session);
        state.session.context_used = event.context_used;
        state.session.context_max = event.context_max;
      }
      updateContext(event.context_used, event.context_max);
      refreshSessions();
      break;
    }
    case 'notice': {
      appendNotice(event.message || '');
      break;
    }
    case 'cancelled': {
      removeTyping();
      appendNotice('Генерация остановлена.');
      break;
    }
    case 'error': {
      removeTyping();
      appendNotice(event.message || 'Неизвестная ошибка', 'error');
      break;
    }
    default:
      break;
  }
}

/* ------------------------------------------------------------------ stream */

async function submitPrompt() {
  if (state.streaming) return;
  const promptNode = $('#prompt');
  const text = promptNode.value.trim();
  const attachments = state.attachments.slice();
  if (!text && !attachments.length) return;

  if (!state.config || !state.config.providers || !state.config.providers.length) {
    toast('Сначала подключите провайдера и модель.', 'error');
    showView('settings');
    return;
  }

  if (!state.session) {
    await newSession();
    if (!state.session) return;
  }

  const sessionId = state.session.id;
  state.attachments = [];
  renderAttachments();
  promptNode.value = '';
  autosizePrompt();

  if (state.session.messages && state.session.messages.length === 0) {
    const box = messagesEl();
    const empty = $('.session-empty', box);
    if (empty) empty.remove();
    const panel = $('.empty-panel', box);
    if (panel) panel.remove();
  }

  beginTurn();
  turn.lastUserText = text;
  state.streaming = true;
  updateComposer();
  showTyping();

  const controller = new AbortController();
  state.abort = controller;

  try {
    const response = await fetch('/api/chat', {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ session_id: sessionId, text, attachments }),
      signal: controller.signal,
    });

    if (!response.ok) {
      let message = 'HTTP ' + response.status;
      try {
        const data = await response.json();
        if (data && data.error) message = data.error;
      } catch (error) {
        /* ignore */
      }
      throw new Error(message);
    }

    const reader = response.body.getReader();
    const decoder = new TextDecoder();
    let buffer = '';

    while (true) {
      const chunk = await reader.read();
      if (chunk.done) break;
      buffer += decoder.decode(chunk.value, { stream: true });

      let boundary = buffer.search(/\r?\n\r?\n/);
      while (boundary !== -1) {
        const block = buffer.slice(0, boundary);
        buffer = buffer.slice(boundary + (buffer[boundary] === '\r' ? 4 : 2));
        processSseBlock(block);
        boundary = buffer.search(/\r?\n\r?\n/);
      }
    }
    if (buffer.trim()) processSseBlock(buffer);
  } catch (error) {
    removeTyping();
    if (error.name === 'AbortError') {
      appendNotice('Генерация остановлена.');
    } else {
      appendNotice(error.message || String(error), 'error');
      if (promptNode.value.trim() === '' && text) {
        promptNode.value = text;
        autosizePrompt();
      }
    }
  } finally {
    state.streaming = false;
    state.abort = null;
    removeTyping();
    if (turn && turn.assistant) turn.assistant.stateLabel.textContent = '';
    updateComposer();
    if (state.session) {
      updateContext(state.session.context_used, state.session.context_max);
    }
    refreshSessions();
  }
}

function processSseBlock(block) {
  block.split(/\r?\n/).forEach((line) => {
    if (!line.startsWith('data:')) return;
    const data = line.slice(5).trim();
    if (!data || data === 'ping') return;
    let event;
    try {
      event = JSON.parse(data);
    } catch (error) {
      return;
    }
    handleEvent(event);
  });
}

async function stopStream() {
  if (!state.session) return;
  try {
    await api('/api/chat/cancel', {
      method: 'POST',
      body: { session_id: state.session.id },
    });
  } catch (error) {
    /* ignore */
  }
  if (state.abort) state.abort.abort();
}

/* --------------------------------------------------------------- composer */

function autosizePrompt() {
  const node = $('#prompt');
  if (!node) return;
  node.style.height = 'auto';
  node.style.height = Math.min(node.scrollHeight, 220) + 'px';
}

function updateComposer() {
  const prompt = $('#prompt');
  const send = $('#send');
  const stop = $('#stop-button');
  if (!prompt || !send || !stop) return;

  prompt.disabled = state.streaming;
  send.disabled = state.streaming;
  send.classList.toggle('hidden', state.streaming);
  stop.classList.toggle('hidden', !state.streaming);

  const foot = $('#composer-context');
  const workspace = currentWorkspace();
  if (foot) {
    foot.textContent = workspace
      ? 'Агент работает в «' + basename(workspace) + '» · действия вне папки запрещены'
      : 'Выберите папку проекта, чтобы агент получил доступ к файлам';
  }
  prompt.placeholder = state.streaming
    ? 'Агент выполняет задачу…'
    : state.session
    ? 'Опишите задачу для агента…'
    : 'Опишите задачу — сессия создастся автоматически…';
}

async function attachFiles() {
  try {
    const payload = { initial: currentWorkspace() || undefined };
    const result = await api('/api/dialog/files', { method: 'POST', body: payload });
    const paths = (result && result.paths) || [];
    paths.forEach((path) => {
      if (!state.attachments.includes(path)) state.attachments.push(path);
    });
    renderAttachments();
    updateComposer();
  } catch (error) {
    toast('Не удалось прикрепить файлы: ' + error.message, 'error');
  }
}

function renderAttachments() {
  const box = $('#attachments');
  if (!box) return;
  clear(box);
  if (!state.attachments.length) {
    box.classList.add('hidden');
    return;
  }
  box.classList.remove('hidden');
  state.attachments.forEach((path, index) => {
    const chip = el('div', 'attachment');
    chip.append(icon('paperclip', 'attachment-icon'), el('span', 'attachment-name', basename(path)));
    chip.title = path;
    const remove = el('button', 'attachment-remove');
    remove.setAttribute('aria-label', 'Убрать файл');
    remove.innerHTML = icon('close');
    remove.addEventListener('click', () => {
      state.attachments.splice(index, 1);
      renderAttachments();
      updateComposer();
    });
    chip.append(remove);
    box.append(chip);
  });
}

/* ------------------------------------------------------------------ files */

function resetFiles() {
  state.files = {
    root: null,
    nodes: new Map(),
    selected: null,
    preview: null,
    loading: false,
  };
}

function nodeFor(path) {
  if (!state.files.nodes.has(path)) {
    state.files.nodes.set(path, {
      entries: null,
      loading: false,
      error: '',
      open: path === '.',
    });
  }
  return state.files.nodes.get(path);
}

async function ensureFiles() {
  const view = $('#view-files');
  if (!view) return;
  clear(view);
  const workspace = currentWorkspace();
  if (!workspace) {
    view.append(
      emptyPanel(
        'T',
        'Проект не выбран',
        'Файлы доступны только внутри выбранной папки. Выберите проект, чтобы просматривать структуру.',
        'Выбрать проект',
        chooseProject
      )
    );
    return;
  }

  const layout = el('div', 'files-layout');
  const tree = el('div', 'files-tree');
  const head = el('div', 'panel-head');
  head.append(el('span', null, basename(workspace)));
  const actions = el('div', 'panel-actions');
  const refresh = el('button', 'icon-btn small');
  refresh.title = 'Обновить';
  refresh.innerHTML = icon('refresh');
  refresh.addEventListener('click', () => {
    resetFiles();
    ensureFiles();
  });
  const reveal = el('button', 'icon-btn small');
  reveal.title = 'Открыть папку в Проводнике';
  reveal.innerHTML = icon('external');
  reveal.addEventListener('click', () => revealPath(workspace));
  actions.append(refresh, reveal);
  head.append(actions);
  const treeRoot = el('div', 'tree-root');
  treeRoot.id = 'tree-root';
  tree.append(head, treeRoot);

  const preview = el('div', 'file-preview');
  preview.id = 'file-preview';
  layout.append(tree, preview);
  view.append(layout);

  renderTree();
  renderPreview();
  if (!state.files.root) await loadDir('.');
}

async function loadDir(path) {
  const node = nodeFor(path);
  if (node.loading) return;
  node.loading = true;
  node.error = '';
  if (path === '.') state.files.root = node;
  renderTree();
  try {
    const workspace = currentWorkspace();
    const query =
      '?workspace=' + encodeURIComponent(workspace) + '&path=' + encodeURIComponent(path);
    const data = await api('/api/tree' + query);
    node.entries = data.entries || [];
    node.open = true;
    if (path === '.') state.files.root = node;
  } catch (error) {
    node.error = error.message;
  } finally {
    node.loading = false;
    renderTree();
  }
}

function toggleDir(path) {
  const node = nodeFor(path);
  if (node.open) {
    node.open = false;
    renderTree();
    return;
  }
  node.open = true;
  if (!node.entries) loadDir(path);
  else renderTree();
}

function renderTree() {
  const root = $('#tree-root');
  if (!root) return;
  clear(root);
  const base = state.files.root;
  if (!base) {
    root.append(el('div', 'tree-loading', 'Загрузка…'));
    return;
  }
  if (base.error) {
    root.append(el('div', 'tree-error', base.error));
    return;
  }
  if (!base.entries || !base.entries.length) {
    root.append(el('div', 'tree-loading', 'Папка пуста'));
    return;
  }
  renderTreeEntries(root, base.entries, 0);
}

function renderTreeEntries(container, entries, depth) {
  entries.forEach((entry) => {
    const row = el('button', 'tree-row');
    row.style.paddingLeft = 8 + depth * 14 + 'px';
    if (state.files.selected === entry.path) row.classList.add('selected');

    if (entry.is_dir) {
      const node = state.files.nodes.get(entry.path);
      const caret = el('span', 'tree-caret');
      caret.innerHTML = icon(node && node.open ? 'caret-down' : 'caret-right');
      const folder = el('span', 'tree-icon');
      folder.innerHTML = icon(node && node.open ? 'folder-open' : 'folder');
      const name = el('span', 'tree-name', entry.name);
      row.append(caret, folder, name);
      row.title = entry.path;
      row.addEventListener('click', () => toggleDir(entry.path));
      container.append(row);

      if (node && node.open) {
        if (node.loading) {
          const loading = el('div', 'tree-loading', 'Загрузка…');
          loading.style.paddingLeft = 30 + depth * 14 + 'px';
          container.append(loading);
        } else if (node.error) {
          const error = el('div', 'tree-error', node.error);
          error.style.paddingLeft = 30 + depth * 14 + 'px';
          container.append(error);
        } else if (node.entries) {
          renderTreeEntries(container, node.entries, depth + 1);
        }
      }
    } else {
      const caret = el('span', 'tree-caret');
      const file = el('span', 'tree-icon');
      file.innerHTML = icon('file');
      const name = el('span', 'tree-name', entry.name);
      row.append(caret, file, name);
      row.title = entry.path;
      row.addEventListener('click', () => openFile(entry.path));
      container.append(row);
    }
  });
}

async function openFile(path) {
  state.files.selected = path;
  renderTree();
  const preview = $('#file-preview');
  if (!preview) return;
  clear(preview);
  preview.append(el('div', 'preview-notice', 'Чтение файла…'));
  try {
    const workspace = currentWorkspace();
    const query =
      '?workspace=' + encodeURIComponent(workspace) + '&path=' + encodeURIComponent(path);
    state.files.preview = await api('/api/file' + query);
    state.files.preview.path = path;
  } catch (error) {
    state.files.preview = { path, error: error.message };
  }
  renderPreview();
}

function renderPreview() {
  const preview = $('#file-preview');
  if (!preview) return;
  clear(preview);
  const data = state.files.preview;

  if (!data) {
    const empty = el('div', 'preview-empty');
    empty.textContent = 'Выберите файл в дереве проекта, чтобы посмотреть содержимое.';
    preview.append(empty);
    return;
  }

  const head = el('div', 'preview-head');
  const path = el('span', 'preview-path', data.path || '');
  path.title = data.path || '';
  const meta = el('span', 'preview-meta');
  const reveal = el('button', 'icon-btn small');
  reveal.title = 'Показать в Проводнике';
  reveal.innerHTML = icon('external');
  reveal.addEventListener('click', () =>
    revealPath(joinPath(currentWorkspace(), data.path))
  );
  head.append(path, meta, reveal);
  preview.append(head);

  if (data.error) {
    const body = el('div', 'preview-body');
    body.append(el('div', 'preview-notice', data.error));
    preview.append(body);
    return;
  }

  if (data.binary) {
    meta.textContent = formatBytes(data.size) + ' · бинарный';
    const body = el('div', 'preview-body');
    body.append(el('div', 'preview-notice', 'Бинарный файл — предпросмотр недоступен.'));
    preview.append(body);
    return;
  }

  meta.textContent =
    formatBytes(data.size) + (data.truncated ? ' · показаны первые 1 МБ' : '');
  const body = el('div', 'preview-body');
  const pre = el('pre', null, data.content || '');
  body.append(pre);
  preview.append(body);
}

function joinPath(base, relative) {
  if (!relative) return base;
  const separator = base.includes('\\') ? '\\' : '/';
  return base.replace(/[\\/]+$/, '') + separator + relative.replace(/^[\\/]+/, '');
}

async function revealPath(path) {
  try {
    await api('/api/reveal', { method: 'POST', body: { path } });
  } catch (error) {
    toast(error.message, 'error');
  }
}

/* ------------------------------------------------------------------ modal */

let modalNode = null;
let modalResolve = null;

function closeModal() {
  if (modalNode) {
    modalNode.remove();
    modalNode = null;
  }
  if (modalResolve) {
    const resolve = modalResolve;
    modalResolve = null;
    resolve(false);
  }
}

function openModal(options) {
  closeModal();
  const overlay = el('div', 'modal-overlay');
  const modal = el('div', 'modal' + (options.size === 'small' ? ' small' : '') + (options.wide ? ' wide' : ''));
  const head = el('div', 'modal-head');
  head.append(el('h2', null, options.title || ''));
  const close = el('button', 'icon-btn');
  close.setAttribute('aria-label', 'Закрыть');
  close.innerHTML = icon('close');
  close.addEventListener('click', closeModal);
  head.append(close);

  const body = el('div', 'modal-body');
  if (options.body instanceof Node) body.append(options.body);
  else if (options.body) body.innerHTML = options.body;

  modal.append(head, body);

  const closeFn = () => closeModal();
  if (options.actions && options.actions.length) {
    const foot = el('div', 'modal-foot');
    options.actions.forEach((action) => {
      const button = el(
        'button',
        'btn' + (action.primary ? ' primary' : '') + (action.danger ? ' danger-text' : ''),
        action.label
      );
      button.addEventListener('click', async () => {
        if (action.onClick) {
          button.disabled = true;
          try {
            const result = await action.onClick(closeFn);
            if (result === false) {
              button.disabled = false;
              return;
            }
          } catch (error) {
            toast(error.message || String(error), 'error');
            button.disabled = false;
            return;
          }
          button.disabled = false;
        }
        closeFn();
      });
      foot.append(button);
    });
    modal.append(foot);
  }

  overlay.append(modal);
  overlay.addEventListener('mousedown', (event) => {
    if (event.target === overlay) closeModal();
  });
  document.body.append(overlay);
  modalNode = overlay;

  const firstInput = $('input, textarea, select', body);
  if (firstInput) setTimeout(() => firstInput.focus(), 30);
  return { overlay, modal, body, close: closeFn };
}

function confirmDialog(title, message, confirmLabel) {
  return new Promise((resolve) => {
    const body = el('p', 'modal-text', message);
    const modal = openModal({
      title,
      size: 'small',
      body,
      actions: [
        { label: 'Отмена' },
        {
          label: confirmLabel || 'Подтвердить',
          primary: true,
          onClick: () => {
            resolve(true);
            modalResolve = null;
            return true;
          },
        },
      ],
    });
    modalResolve = resolve;
  });
}

/* --------------------------------------------------------------- settings */

const PRESETS = [
  { name: 'OpenAI', url: 'https://api.openai.com/v1' },
  { name: 'OpenRouter', url: 'https://openrouter.ai/api/v1' },
  { name: 'DeepSeek', url: 'https://api.deepseek.com/v1' },
  { name: 'Groq', url: 'https://api.groq.com/openai/v1' },
  { name: 'Mistral', url: 'https://api.mistral.ai/v1' },
  { name: 'Together', url: 'https://api.together.xyz/v1' },
  { name: 'Ollama', url: 'http://localhost:11434/v1' },
  { name: 'LM Studio', url: 'http://localhost:1234/v1' },
];

function renderSettings() {
  const view = $('#view-settings');
  if (!view || !state.config) return;
  clear(view);

  const scroll = el('div', 'settings-scroll');
  const head = el('div', 'settings-head');
  head.append(el('h1', null, 'Настройки'));
  head.append(
    el(
      'p',
      null,
      'Провайдеры и модели, параметры агента и место хранения данных. Все настройки остаются на этом компьютере.'
    )
  );
  scroll.append(head);

  scroll.append(renderProvidersSection());
  scroll.append(renderAppearanceSection());
  scroll.append(renderBehaviorSection());
  scroll.append(renderDataSection());
  view.append(scroll);
}

function sectionHead(title, subtitle, actionLabel, action) {
  const head = el('div', 'section-head');
  const text = el('div');
  text.append(el('h2', null, title));
  if (subtitle) text.append(el('p', 'section-sub', subtitle));
  head.append(text);
  if (actionLabel) {
    const button = el('button', 'btn', actionLabel);
    button.addEventListener('click', action);
    head.append(button);
  }
  return head;
}

function renderProvidersSection() {
  const section = el('div', 'settings-section');
  section.append(
    sectionHead(
      'Провайдеры и модели',
      'Любой OpenAI-совместимый endpoint: облачный сервис или локальный сервер.',
      'Добавить',
      () => openProviderModal(null)
    )
  );

  const list = el('div', 'provider-list');
  const providers = state.config.providers || [];
  if (!providers.length) {
    const empty = el('div', 'provider-empty');
    empty.append(
      el('p', null, 'Провайдеров пока нет. Добавьте endpoint, чтобы выбрать модель и начать диалог.')
    );
    const button = el('button', 'btn primary', 'Добавить провайдера');
    button.addEventListener('click', () => openProviderModal(null));
    empty.append(button);
    list.append(empty);
  } else {
    providers.forEach((provider) => list.append(providerCard(provider)));
  }
  section.append(list);
  return section;
}

function providerCard(provider) {
  const card = el('div', 'provider-card');
  const top = el('div', 'provider-top');
  const main = el('div', 'provider-main');

  const title = el('div', 'provider-title');
  title.append(el('h3', null, provider.name), el('span', 'provider-status'));
  const url = el('div', 'provider-url', provider.base_url);
  url.title = provider.base_url;
  const meta = el(
    'div',
    'provider-meta',
    (provider.models.length || 0) +
      ' моделей · ' +
      (provider.has_key ? 'ключ сохранён' : 'без ключа')
  );
  main.append(title, url, meta);

  const actions = el('div', 'provider-actions');
  const refresh = el('button', 'btn', 'Обновить');
  refresh.title = 'Загрузить список моделей с endpoint';
  refresh.addEventListener('click', () => refreshProvider(provider, refresh));
  const test = el('button', 'btn', 'Проверить');
  test.addEventListener('click', () => testProvider(provider, test));
  const edit = el('button', 'icon-btn');
  edit.title = 'Изменить';
  edit.innerHTML = icon('edit');
  edit.addEventListener('click', () => openProviderModal(provider));
  const remove = el('button', 'icon-btn');
  remove.title = 'Удалить провайдера';
  remove.innerHTML = icon('trash');
  remove.addEventListener('click', () => deleteProvider(provider));
  actions.append(refresh, test, edit, remove);

  top.append(main, actions);
  card.append(top);

  if (provider.models && provider.models.length) {
    const chips = el('div', 'model-chips');
    const active = currentModel();
    provider.models.forEach((model) => {
      const chip = el('button', 'model-chip');
      if (
        active &&
        active.provider.id === provider.id &&
        active.model &&
        active.model.id === model.id
      ) {
        chip.classList.add('active');
      }
      chip.append(el('span', 'model-chip-name', model.name || model.id));
      chip.append(el('span', 'model-chip-ctx', formatTokens(model.context)));
      chip.title = model.id + ' · ' + model.context + ' токенов';
      chip.addEventListener('click', () => selectModel(provider.id, model.id));
      chips.append(chip);
    });
    card.append(chips);
  } else {
    card.append(
      el(
        'p',
        'muted-small',
        'Список моделей пуст. Нажмите «Обновить», чтобы загрузить его с сервера, или добавьте модели вручную.'
      )
    );
  }
  return card;
}

function fieldBlock(labelText, control, hint) {
  const wrap = el('div', 'field');
  wrap.append(el('label', null, labelText), control);
  if (hint) wrap.append(el('p', 'field-hint', hint));
  return wrap;
}

function formatNumberValue(value, step) {
  const decimals = String(step).includes('.') ? String(step).split('.')[1].length : 0;
  const n = Number(value);
  if (!Number.isFinite(n)) return String(value);
  if (decimals === 0) return String(Math.round(n));
  return String(parseFloat(n.toFixed(decimals)));
}

function numberField(label, value, min, max, step, hint, onChange) {
  const input = el('input');
  input.type = 'number';
  input.min = String(min);
  input.max = String(max);
  input.step = String(step);
  input.value = formatNumberValue(value, step);
  input.addEventListener('change', () => {
    let next = Number(input.value);
    if (!Number.isFinite(next)) next = value;
    next = Math.max(min, Math.min(max, next));
    input.value = formatNumberValue(next, step);
    onChange(next);
  });
  return fieldBlock(label, input, hint);
}

function renderAppearanceSection() {
  const section = el('div', 'settings-section');
  section.append(
    sectionHead('Оформление', 'Настройки внешнего вида интерфейса.')
  );

  const grid = el('div', 'settings-grid');

  const theme = el('select');
  [
    { value: 'system', label: 'Автоматически' },
    { value: 'light', label: 'Светлая' },
    { value: 'dark', label: 'Тёмная' },
  ].forEach((option) => {
    const node = el('option', null, option.label);
    node.value = option.value;
    theme.append(node);
  });
  const current = state.config && state.config.theme;
  theme.value = ['system', 'light', 'dark'].includes(current) ? current : 'system';
  theme.addEventListener('change', () => updateConfig({ theme: theme.value }));
  grid.append(fieldBlock('Тема', theme, '«Автоматически» использует текущую тему оформления Windows.'));

  section.append(grid);
  return section;
}

function renderBehaviorSection() {
  const section = el('div', 'settings-section');
  section.append(
    sectionHead('Поведение агента', 'Тонкие настройки цикла: сколько шагов делать и когда спрашивать разрешение.')
  );

  const grid = el('div', 'settings-grid');
  grid.append(
    numberField(
      'Максимум шагов',
      state.config.max_steps,
      1,
      100,
      1,
      'Сколько раз модель может вызвать инструменты в одном запросе.',
      (value) => updateConfig({ max_steps: value })
    )
  );
  grid.append(
    numberField(
      'Температура',
      state.config.temperature,
      0,
      2,
      0.1,
      '0 — предсказуемо, 1 — свободнее. Для кода обычно 0.1–0.3.',
      (value) => updateConfig({ temperature: value })
    )
  );


  grid.append(
    checkboxField(
      'Автоматически разрешать изменения файлов',
      state.config.auto_approve_edits,
      'Запись, изменение и создание папок будут выполняться без отдельного подтверждения.',
      (checked) => updateConfig({ auto_approve_edits: checked })
    )
  );
  grid.append(
    checkboxField(
      'Автоматически разрешать команды',
      state.config.auto_approve_commands,
      'Команды оболочки будут выполняться сразу. Включайте только для доверенных проектов.',
      (checked) => updateConfig({ auto_approve_commands: checked })
    )
  );
  section.append(grid);
  return section;
}

function checkboxField(labelText, checked, hint, onChange) {
  const wrap = el('div', 'field checkbox');
  const label = el('label');
  const input = el('input');
  input.type = 'checkbox';
  input.checked = !!checked;
  input.addEventListener('change', () => onChange(input.checked));
  label.append(input, el('span', null, labelText));
  wrap.append(label);
  if (hint) wrap.append(el('p', 'field-hint', hint));
  return wrap;
}

function renderDataSection() {
  const section = el('div', 'settings-section');
  section.append(
    sectionHead('Данные', 'Конфигурация, сессии и журнал приложения хранятся в профиле пользователя.')
  );

  const rows = el('div');

  const dataRow = el('div', 'data-row');
  const dataText = el('div');
  dataText.append(el('div', 'data-label', 'Папка данных'));
  dataText.append(el('code', null, state.dataDir || '—'));
  const openData = el('button', 'btn', 'Открыть');
  openData.addEventListener('click', () => revealPath(state.dataDir));
  dataRow.append(dataText, openData);

  const versionRow = el('div', 'data-row');
  const versionText = el('div');
  versionText.append(el('div', 'data-label', 'Версия'));
  versionText.append(el('code', null, 'TARGET ' + (state.version || '—')));
  const note = el('span', 'muted-small', 'Локальный агент');
  versionRow.append(versionText, note);

  rows.append(dataRow, versionRow);
  section.append(rows);
  return section;
}

async function updateConfig(patch) {
  try {
    const result = await api('/api/config', { method: 'PUT', body: patch });
    state.config = result.config;
    applyTheme();
    renderTopbar();
    renderModelMenu();
    return result.config;
  } catch (error) {
    toast('Не удалось сохранить настройки: ' + error.message, 'error');
    throw error;
  }
}

async function reloadConfig() {
  const data = await api('/api/config');
  state.config = data.config;
  applyTheme();
  renderTopbar();
  renderModelMenu();
  if (state.view === 'settings') renderSettings();
}

async function refreshProvider(provider, button) {
  const original = button.textContent;
  button.disabled = true;
  button.textContent = 'Загрузка…';
  try {
    const result = await api(
      '/api/providers/' + encodeURIComponent(provider.id) + '/refresh',
      { method: 'POST', body: {} }
    );
    await reloadConfig();
    toast('Моделей доступно: ' + result.count);
  } catch (error) {
    toast('Не удалось загрузить модели: ' + error.message, 'error');
  } finally {
    button.disabled = false;
    button.textContent = original;
  }
}

async function testProvider(provider, button) {
  const original = button.textContent;
  button.disabled = true;
  button.textContent = 'Проверка…';
  try {
    const result = await api(
      '/api/providers/' + encodeURIComponent(provider.id) + '/test',
      { method: 'POST', body: {} }
    );
    toast(
      'Подключение работает · ' +
        result.count +
        ' моделей · ' +
        result.latency_ms +
        ' мс'
    );
  } catch (error) {
    toast('Ошибка подключения: ' + error.message, 'error');
  } finally {
    button.disabled = false;
    button.textContent = original;
  }
}

async function deleteProvider(provider) {
  const ok = await confirmDialog(
    'Удалить провайдера?',
    '«' +
      provider.name +
      '» и его список моделей будут удалены. Сессии, использовавшие эти модели, останутся.',
    'Удалить'
  );
  if (!ok) return;
  try {
    await api('/api/providers/' + encodeURIComponent(provider.id), { method: 'DELETE' });
    await reloadConfig();
    toast('Провайдер удалён');
  } catch (error) {
    toast(error.message, 'error');
  }
}

function parseModels(text) {
  return text
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter(Boolean)
    .map((line) => {
      const parts = line.split('|');
      const id = parts[0].trim();
      let context = Number((parts[1] || '').trim());
      if (!Number.isFinite(context) || context <= 0) context = 0;
      return { id, name: id, context };
    })
    .filter((model) => model.id)
    .map((model) => {
      if (!model.context) delete model.context;
      return model;
    });
}

function openProviderModal(provider) {
  const editing = !!provider;
  let currentProvider = provider ? { ...provider, models: [...(provider.models || [])] } : null;
  let models = (provider?.models || []).map((m) => ({ id: m.id, name: m.name || m.id, context: m.context || 0 }));
  let filterText = '';

  const body = el('div');

  const nameInput = el('input');
  nameInput.type = 'text';
  nameInput.placeholder = 'OpenRouter';
  nameInput.value = provider ? provider.name : '';

  const urlInput = el('input');
  urlInput.type = 'text';
  urlInput.placeholder = 'https://openrouter.ai/api/v1';
  urlInput.value = provider ? provider.base_url : '';
  urlInput.spellcheck = false;

  const keyInput = el('input');
  keyInput.type = 'password';
  keyInput.placeholder = editing && provider.has_key ? 'Оставьте пустым, чтобы не менять' : 'Необязательно';
  keyInput.spellcheck = false;

  body.append(
    fieldBlock('Название', nameInput, 'Имя, под которым провайдер будет виден в списке.'),
    fieldBlock('Base URL', urlInput, 'Например, https://api.openai.com/v1. Суффикс /chat/completions добавится сам.'),
    fieldBlock(
      'API-ключ',
      keyInput,
      editing
        ? 'Введите новый ключ, чтобы заменить старый. Пустое поле оставит ключ как есть.'
        : 'Для локальных серверов (Ollama, LM Studio) ключ можно оставить пустым.'
    )
  );

  // Models picker
  const editor = el('div', 'models-editor');
  const modelsHead = el('div', 'models-picker-head');
  const modelsTitle = el('div');
  modelsTitle.append(el('label', null, 'Модели'));
  const modelsCount = el('span', 'muted-small', '');
  modelsTitle.append(modelsCount);
  modelsHead.append(modelsTitle);

  const modelsActions = el('div', 'models-picker-actions');
  const loadBtn = el('button', 'btn', 'Загрузить с API');
  loadBtn.type = 'button';
  const clearBtn = el('button', 'btn', 'Очистить');
  clearBtn.type = 'button';
  modelsActions.append(loadBtn, clearBtn);
  modelsHead.append(modelsActions);
  editor.append(modelsHead);

  const searchInput = el('input', 'models-search');
  searchInput.type = 'text';
  searchInput.placeholder = 'Поиск модели...';
  searchInput.spellcheck = false;
  editor.append(searchInput);

  const modelsList = el('div', 'models-picker-list');
  editor.append(modelsList);

  const manualRow = el('div', 'models-manual-row');
  const manualInput = el('input');
  manualInput.type = 'text';
  manualInput.placeholder = 'Добавить модель вручную (id)';
  manualInput.spellcheck = false;
  const addManualBtn = el('button', 'btn', 'Добавить');
  addManualBtn.type = 'button';
  manualRow.append(manualInput, addManualBtn);
  editor.append(manualRow);

  const modelsHint = el('p', 'field-hint', 'Загрузите модели с API или добавьте вручную. Кнопка удаления убирает модель из списка.');
  editor.append(modelsHint);
  body.append(editor);

  function updateCount() {
    modelsCount.textContent = models.length ? `Моделей: ${models.length}` : 'Список пуст';
  }

  function renderModelsList() {
    clear(modelsList);
    const q = filterText.trim().toLowerCase();
    const items = models.filter((m) => !q || m.id.toLowerCase().includes(q) || (m.name || '').toLowerCase().includes(q));
    if (!items.length) {
      modelsList.append(el('div', 'models-picker-empty', models.length ? 'Ничего не найдено.' : 'Список моделей пуст. Нажмите «Загрузить с API» или добавьте модель вручную.'));
      updateCount();
      return;
    }
    items.forEach((model) => {
      const row = el('div', 'model-pick-row');
      const info = el('div', 'model-pick-info');
      info.append(el('span', 'model-pick-id', model.id));
      const meta = el('span', 'model-pick-meta', model.context ? formatTokens(model.context) + ' ctx' : '');
      const delBtn = el('button', 'icon-btn model-remove-btn');
      delBtn.type = 'button';
      delBtn.title = 'Удалить модель';
      delBtn.setAttribute('aria-label', 'Удалить модель');
      delBtn.innerHTML = icon('trash');
      delBtn.addEventListener('click', (e) => {
        e.preventDefault();
        e.stopPropagation();
        models = models.filter((m) => m.id !== model.id);
        renderModelsList();
      });
      row.append(info, meta, delBtn);
      modelsList.append(row);
    });
    updateCount();
  }

  function addManualModel() {
    const id = manualInput.value.trim();
    if (!id) return;
    if (!models.some((m) => m.id === id)) {
      models.push({ id, name: id, context: 0 });
    }
    manualInput.value = '';
    renderModelsList();
  }

  searchInput.addEventListener('input', () => {
    filterText = searchInput.value;
    renderModelsList();
  });

  addManualBtn.addEventListener('click', addManualModel);
  manualInput.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') {
      e.preventDefault();
      addManualModel();
    }
  });

  clearBtn.addEventListener('click', () => {
    models = [];
    renderModelsList();
  });

  async function saveProviderPayload() {
    const name = nameInput.value.trim();
    const baseUrl = urlInput.value.trim().replace(/\/+$/, '');
    if (!name) {
      toast('Укажите название провайдера.', 'error');
      return null;
    }
    if (!baseUrl) {
      toast('Укажите Base URL.', 'error');
      return null;
    }
    const payload = { name, base_url: baseUrl };
    if (currentProvider) payload.id = currentProvider.id;
    if (keyInput.value.trim()) payload.api_key = keyInput.value.trim();
    payload.models = models.map((m) => ({ id: m.id, name: m.name || m.id, context: m.context || 0 }));
    const result = await api('/api/providers', { method: 'POST', body: payload });
    currentProvider = result.provider;
    await reloadConfig();
    return result.provider;
  }

  loadBtn.addEventListener('click', async () => {
    const original = loadBtn.textContent;
    loadBtn.disabled = true;
    loadBtn.textContent = 'Загрузка...';
    try {
      const saved = await saveProviderPayload();
      if (!saved) return;
      const refreshed = await api(
        '/api/providers/' + encodeURIComponent(saved.id) + '/refresh',
        { method: 'POST', body: {} }
      );
      await reloadConfig();
      const fresh = (state.config.providers || []).find((p) => p.id === saved.id);
      const fetched = (fresh && fresh.models) || [];
      fetched.forEach((m) => {
        if (!models.some((k) => k.id === m.id)) {
          models.push({ id: m.id, name: m.name || m.id, context: m.context || 0 });
        }
      });
      models.sort((a, b) => a.id.toLowerCase().localeCompare(b.id.toLowerCase()));
      renderModelsList();
      toast('Загружено моделей: ' + (refreshed.count || fetched.length));
    } catch (error) {
      toast('Не удалось загрузить модели: ' + error.message, 'error');
    } finally {
      loadBtn.disabled = false;
      loadBtn.textContent = original;
    }
  });

  renderModelsList();
  updateCount();

  const actions = [
    { label: 'Отмена' },
    {
      label: editing ? 'Сохранить' : 'Добавить',
      primary: true,
      onClick: async () => {
        const saved = await saveProviderPayload();
        if (!saved) return false;
        toast('Провайдер сохранён');
        return true;
      },
    },
  ];

  openModal({
    title: editing ? 'Изменить провайдера' : 'Новый провайдер',
    body,
    actions,
    wide: true,
  });
}

/* ---------------------------------------------------------------- bootstrap */

document.addEventListener('contextmenu', (event) => {
  event.preventDefault();
});

document.addEventListener('keydown', (event) => {
  const key = (event.key || '').toLowerCase();
  if (key === 'f12') { event.preventDefault(); return; }
  if (event.ctrlKey && event.shiftKey && ['i', 'j', 'c'].includes(key)) { event.preventDefault(); return; }
});

window.addEventListener('error', (event) => {
  if (event && event.message) {
    console.error(event.message);
  }
});
