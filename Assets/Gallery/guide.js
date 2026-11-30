/* © Orbis Elite, Inc. */
'use strict';

const variants = {
  dark: {
    file: '../Logos/Horizontal/Svg/kelorin-logo-horizontal-brand-dark-transparent.svg',
    caption: 'Brand dark · White lettering and orange accents on charcoal.',
    alt: 'White and orange Kelorin logo on a charcoal preview surface'
  },
  light: {
    file: '../Logos/Horizontal/Svg/kelorin-logo-horizontal-brand-light-transparent.svg',
    caption: 'Brand light · Black lettering and orange accents on white.',
    alt: 'Black and orange Kelorin logo on a white preview surface'
  },
  orange: {
    file: '../Logos/Horizontal/Svg/kelorin-logo-horizontal-white-transparent.svg',
    caption: 'White on orange · A single-color logo on the signature orange.',
    alt: 'White Kelorin logo on an orange preview surface'
  }
};

document.querySelectorAll('[data-variant]').forEach((button) => {
  button.addEventListener('click', () => {
    const name = button.dataset.variant;
    const variant = variants[name];
    if (!variant) return;
    const image = document.querySelector('#variant-image');
    image.src = variant.file;
    image.alt = variant.alt;
    document.querySelector('#variant-stage').dataset.surface = name;
    document.querySelector('#variant-caption').textContent = variant.caption;
    document.querySelectorAll('[data-variant]').forEach((item) => {
      item.setAttribute('aria-pressed', String(item === button));
    });
  });
});

async function copyText(value) {
  if (navigator.clipboard && window.isSecureContext) {
    try {
      await navigator.clipboard.writeText(value);
      return true;
    } catch (_) {
      // Local documents may restrict clipboard access; retain a local fallback.
    }
  }
  const field = document.createElement('textarea');
  field.value = value;
  field.setAttribute('aria-label', 'Color value to copy');
  field.style.position = 'fixed';
  field.style.left = '-9999px';
  document.body.appendChild(field);
  field.select();
  let copied = false;
  try { copied = document.execCommand('copy'); } catch (_) { copied = false; }
  field.remove();
  return copied;
}

document.querySelectorAll('[data-copy]').forEach((button) => {
  button.addEventListener('click', async () => {
    const value = button.dataset.copy;
    const copied = await copyText(value);
    const status = document.querySelector('#copy-status');
    status.textContent = copied ? 'Copied ' + value + ' to the clipboard.' : 'Copy this value: ' + value;
    button.focus({ preventScroll: true });
  });
});

if ('IntersectionObserver' in window) {
  const links = [...document.querySelectorAll('.contents a')];
  const observer = new IntersectionObserver((entries) => {
    const visible = entries.filter((entry) => entry.isIntersecting);
    if (!visible.length) return;
    const section = visible[0].target.id;
    links.forEach((link) => {
      if (link.hash === '#' + section) link.setAttribute('aria-current', 'location');
      else link.removeAttribute('aria-current');
    });
  }, { rootMargin: '-8% 0px -72% 0px', threshold: 0 });
  document.querySelectorAll('.chapter').forEach((section) => observer.observe(section));
}
