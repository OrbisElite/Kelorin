/*
 * KELORIN | Asset gallery interactions
 *
 * Purpose
 *   Controls filtering, surfaces, size selection, and original-byte downloads.
 *
 * Maintenance
 *   PNG selection changes the export file; SVG retains its vector master.
 *
 * © Orbis Elite, Inc.
 */
'use strict';

let family = 'all';
const cards = [...document.querySelectorAll('article')];

function filter() {
  const query = document.querySelector('#search').value.toLowerCase();
  cards.forEach((card) => {
    card.hidden = (family !== 'all' && card.dataset.family !== family)
      || !card.dataset.name.includes(query);
  });
}

document.querySelectorAll('[data-filter]').forEach((button) => {
  button.onclick = () => {
    family = button.dataset.filter;
    document.querySelectorAll('[data-filter]').forEach((item) => {
      item.classList.toggle('active', item === button);
    });
    filter();
  };
});

document.querySelector('#search').oninput = filter;

document.querySelectorAll('.art').forEach((surface) => {
  surface.dataset.original = surface.className;
});

document.querySelector('#surface').onchange = (event) => {
  document.querySelectorAll('.art').forEach((surface) => {
    surface.className = event.target.value === 'auto'
      ? surface.dataset.original
      : 'art ' + event.target.value;
  });
};

document.querySelectorAll('[data-png-size]').forEach((select) => {
  select.addEventListener('change', () => {
    select.closest('article').querySelector('[data-png-download]')
      .setAttribute('href', select.value);
  });
});

// Preserve native selection state while presenting a consistent size palette.
document.querySelectorAll('select').forEach((select) => {
  const picker = document.createElement('details');
  picker.className = 'size-picker';
  const trigger = document.createElement('summary');
  trigger.setAttribute('aria-label', select.getAttribute('aria-label') || 'Preview surface');
  const panel = document.createElement('div');
  panel.className = 'size-options';
  panel.setAttribute('role', 'group');
  panel.setAttribute('aria-label', trigger.getAttribute('aria-label'));
  const buttons = [...select.options].map((option) => {
    const button = document.createElement('button');
    button.type = 'button';
    button.textContent = option.textContent;
    button.onclick = () => {
      select.value = option.value;
      select.dispatchEvent(new Event('change', { bubbles: true }));
      picker.open = false;
      trigger.focus();
    };
    panel.append(button);
    return button;
  });
  const sync = () => {
    trigger.textContent = select.options[select.selectedIndex].textContent;
    buttons.forEach((button, index) => {
      button.setAttribute('aria-pressed', String(index === select.selectedIndex));
    });
  };
  select.addEventListener('change', sync);
  picker.append(trigger, panel);
  select.after(picker);
  select.hidden = true;
  const label = document.querySelector('label[for="' + select.id + '"]');
  if (label) label.onclick = () => { picker.open = true; trigger.focus(); };
  picker.addEventListener('toggle', () => {
    if (picker.open) document.querySelectorAll('.size-picker').forEach((other) => {
      if (other !== picker) other.open = false;
    });
  });
  picker.addEventListener('keydown', (event) => {
    if (event.key === 'Escape') { picker.open = false; trigger.focus(); }
    if (['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(event.key)) {
      event.preventDefault();
      picker.open = true;
      const index = buttons.indexOf(document.activeElement);
      const next = event.key === 'Home' ? 0 : event.key === 'End' ? buttons.length - 1
        : event.key === 'ArrowDown' ? (index + 1) % buttons.length
        : (index <= 0 ? buttons.length : index) - 1;
      buttons[next].focus();
    }
  });
  sync();
});
document.addEventListener('click', (event) => {
  document.querySelectorAll('.size-picker[open]').forEach((picker) => {
    if (!picker.contains(event.target)) picker.open = false;
  });
});

// Original export bytes are bundled locally; no file fetch or resampling is needed.
document.querySelectorAll('a[download]').forEach((link) => {
  link.addEventListener('click', (event) => {
    event.preventDefault();
    const status = document.querySelector('#download-status');
    const path = link.hasAttribute('data-png-download')
      ? link.closest('article').querySelector('[data-png-size]').value
      : link.getAttribute('href');
    try {
      const encoded = window.kelorinDownloads[path];
      if (!encoded) throw new Error('Export unavailable');
      const binary = atob(encoded);
      const bytes = Uint8Array.from(binary, (character) => character.charCodeAt(0));
      const blob = new Blob([bytes], { type: 'application/octet-stream' });
      const url = URL.createObjectURL(blob);
      const anchor = document.createElement('a');
      anchor.href = url;
      anchor.download = path.split('/').pop();
      anchor.hidden = true;
      document.body.append(anchor);
      anchor.click();
      anchor.remove();
      setTimeout(() => URL.revokeObjectURL(url), 60000);
      status.textContent = 'Download requested: ' + path.split('/').pop()
        + '. Check your browser downloads or save prompt.';
    } catch (error) {
      status.textContent = 'Download could not start. Extract the complete package and reload this gallery.';
    }
  });
});
