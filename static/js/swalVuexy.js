// ============================================================================
// SIMBA SWEETALERT VUEXY ENGINE (v6.3)
// Popup konfirmasi, input, dan notifikasi modern sesuai tema Light & Dark
// ============================================================================
(function () {
  let activeResolve = null;
  let activeTimer = null;
  let remainingMs = 0;
  let timerStartedAt = 0;
  let currentKeyHandler = null;

  function ensureSwalRoot() {
    let root = document.getElementById('swalRoot');
    if (!root) {
      root = document.createElement('div');
      root.id = 'swalRoot';
      document.body.appendChild(root);
    }
    return root;
  }

  function getSwalIconSvg(icon) {
    if (icon === 'success') {
      return `<div class="vx-swal-icon is-success">
        <svg viewBox="0 0 52 52" fill="none">
          <circle class="vx-swal-ring" cx="26" cy="26" r="23" stroke="currentColor" stroke-width="2.6"/>
          <path class="vx-swal-mark" d="M16 26.8L22.8 33.4L36.5 19.5" stroke="currentColor" stroke-width="3.2" stroke-linecap="round" stroke-linejoin="round"/>
        </svg>
      </div>`;
    }
    if (icon === 'error' || icon === 'danger') {
      return `<div class="vx-swal-icon is-danger">
        <svg viewBox="0 0 52 52" fill="none">
          <circle class="vx-swal-ring" cx="26" cy="26" r="23" stroke="currentColor" stroke-width="2.6"/>
          <path class="vx-swal-mark" d="M18.5 18.5L33.5 33.5M33.5 18.5L18.5 33.5" stroke="currentColor" stroke-width="3.2" stroke-linecap="round"/>
        </svg>
      </div>`;
    }
    if (icon === 'warning') {
      return `<div class="vx-swal-icon is-warning">
        <svg viewBox="0 0 52 52" fill="none">
          <circle class="vx-swal-ring" cx="26" cy="26" r="23" stroke="currentColor" stroke-width="2.6"/>
          <path class="vx-swal-mark" d="M26 16V28.5" stroke="currentColor" stroke-width="3.2" stroke-linecap="round"/>
          <circle cx="26" cy="35.5" r="2.2" fill="currentColor"/>
        </svg>
      </div>`;
    }
    if (icon === 'question') {
      return `<div class="vx-swal-icon is-primary">
        <svg viewBox="0 0 52 52" fill="none">
          <circle class="vx-swal-ring" cx="26" cy="26" r="23" stroke="currentColor" stroke-width="2.6"/>
          <path class="vx-swal-mark" d="M20.5 21C20.8 17.8 23.2 15.8 26.2 15.8C29.4 15.8 31.6 17.7 31.6 20.4C31.6 22.8 30 24.1 27.9 25.3C26.5 26.1 26 27 26 28.8" stroke="currentColor" stroke-width="3" stroke-linecap="round"/>
          <circle cx="26" cy="35.4" r="2.1" fill="currentColor"/>
        </svg>
      </div>`;
    }
    return `<div class="vx-swal-icon is-info">
      <svg viewBox="0 0 52 52" fill="none">
        <circle class="vx-swal-ring" cx="26" cy="26" r="23" stroke="currentColor" stroke-width="2.6"/>
        <circle cx="26" cy="17.2" r="2.1" fill="currentColor"/>
        <path class="vx-swal-mark" d="M26 23V35.5" stroke="currentColor" stroke-width="3.2" stroke-linecap="round"/>
      </svg>
    </div>`;
  }

  function closeCurrentSwal(result) {
    if (activeTimer) {
      clearTimeout(activeTimer);
      activeTimer = null;
    }
    if (currentKeyHandler) {
      document.removeEventListener('keydown', currentKeyHandler);
      currentKeyHandler = null;
    }
    const root = document.getElementById('swalRoot');
    const bd = root?.querySelector('.vx-swal-backdrop');
    if (bd) {
      bd.classList.add('is-closing');
      setTimeout(() => {
        if (root && root.contains(bd)) root.innerHTML = '';
      }, 160);
    } else if (root) {
      root.innerHTML = '';
    }
    const fn = activeResolve;
    activeResolve = null;
    if (fn) fn(result);
  }

  function openSwal({
    title = '',
    text = '',
    detail = '',
    bodyHtml = '',
    icon = 'info',
    confirmText = 'OK',
    cancelText = '',
    confirmTone = 'primary',
    timer = 0,
    allowBackdropClose = true,
    onConfirm = null
  } = {}) {
    if (activeResolve) closeCurrentSwal(null);
    const root = ensureSwalRoot();

    const toneCls = {
      primary: 'btn-primary',
      danger: 'btn-danger',
      success: 'btn-success',
      warning: 'btn-warning',
      info: 'btn-info'
    }[confirmTone] || 'btn-primary';

    return new Promise((resolve) => {
      activeResolve = resolve;
      root.innerHTML = `
        <div class="vx-swal-backdrop" id="vxSwalBackdrop">
          <div class="vx-swal-card" role="dialog" aria-modal="true">
            ${getSwalIconSvg(icon)}
            ${title ? `<h3 class="vx-swal-title">${esc(title)}</h3>` : ''}
            ${text ? `<p class="vx-swal-text">${esc(text)}</p>` : ''}
            ${detail ? `<div class="vx-swal-detail">${esc(detail)}</div>` : ''}
            ${bodyHtml ? `<div class="vx-swal-custom">${bodyHtml}</div>` : ''}
            <div class="vx-swal-actions">
              ${cancelText ? `<button type="button" class="btn btn-label-secondary vx-swal-btn" id="vxSwalCancel">${esc(cancelText)}</button>` : ''}
              <button type="button" class="btn ${toneCls} vx-swal-btn" id="vxSwalConfirm">${esc(confirmText)}</button>
            </div>
            ${timer > 0 ? `<div class="vx-swal-progress is-${esc(confirmTone)}"><span id="vxSwalBar" style="animation-duration:${timer}ms;"></span></div>` : ''}
          </div>
        </div>`;

      const backdrop = document.getElementById('vxSwalBackdrop');
      const card = backdrop.querySelector('.vx-swal-card');
      const btnOk = document.getElementById('vxSwalConfirm');
      const btnCancel = document.getElementById('vxSwalCancel');

      const handleConfirm = () => {
        if (typeof onConfirm === 'function') {
          const val = onConfirm(card);
          if (val === undefined) return;
          closeCurrentSwal(val);
        } else {
          closeCurrentSwal(true);
        }
      };

      btnOk?.addEventListener('click', handleConfirm);
      btnCancel?.addEventListener('click', () => closeCurrentSwal(cancelText ? false : null));
      backdrop.addEventListener('click', (e) => {
        if (e.target === backdrop && allowBackdropClose) {
          closeCurrentSwal(cancelText ? false : null);
        }
      });

      currentKeyHandler = (e) => {
        if (e.key === 'Escape') {
          e.preventDefault();
          closeCurrentSwal(cancelText ? false : null);
        } else if (e.key === 'Enter' && e.target.tagName !== 'TEXTAREA') {
          e.preventDefault();
          handleConfirm();
        }
      };
      document.addEventListener('keydown', currentKeyHandler);

      const firstInput = card.querySelector('input, textarea, select');
      if (firstInput) {
        setTimeout(() => { firstInput.focus(); firstInput.select?.(); }, 40);
      } else {
        setTimeout(() => btnOk?.focus(), 40);
      }

      if (timer > 0) {
        remainingMs = timer;
        timerStartedAt = Date.now();
        const bar = document.getElementById('vxSwalBar');
        const startCountdown = () => {
          timerStartedAt = Date.now();
          if (bar) bar.style.animationPlayState = 'running';
          activeTimer = setTimeout(() => closeCurrentSwal(true), remainingMs);
        };
        const pauseCountdown = () => {
          if (activeTimer) {
            clearTimeout(activeTimer);
            activeTimer = null;
            remainingMs = Math.max(250, remainingMs - (Date.now() - timerStartedAt));
            if (bar) bar.style.animationPlayState = 'paused';
          }
        };
        card.addEventListener('mouseenter', pauseCountdown);
        card.addEventListener('mouseleave', startCountdown);
        startCountdown();
      }
    });
  }

  window.swalConfirm = function ({
    title = 'Konfirmasi Tindakan',
    text = '',
    detail = '',
    icon = 'warning',
    confirmText = 'Ya, Lanjutkan',
    cancelText = 'Batal',
    confirmTone = 'danger'
  } = {}) {
    return openSwal({
      title,
      text,
      detail,
      icon,
      confirmText,
      cancelText,
      confirmTone,
      allowBackdropClose: false
    }).then((res) => Boolean(res));
  };

  window.swalPrompt = function ({
    title = 'Masukkan Data',
    text = '',
    label = '',
    placeholder = '',
    defaultValue = '',
    confirmText = 'Simpan',
    cancelText = 'Batal',
    required = true
  } = {}) {
    return openSwal({
      title,
      text,
      icon: 'question',
      confirmText,
      cancelText,
      confirmTone: 'primary',
      allowBackdropClose: false,
      bodyHtml: `
        <div style="text-align:left;">
          ${label ? `<label for="vxSwalInput">${esc(label)}</label>` : ''}
          <input id="vxSwalInput" type="text" value="${esc(defaultValue)}" placeholder="${esc(placeholder)}" />
          <div id="vxSwalInputErr" class="text-danger mt-1" style="font-size:11px;min-height:14px;"></div>
        </div>`,
      onConfirm: (card) => {
        const inp = card.querySelector('#vxSwalInput');
        const errEl = card.querySelector('#vxSwalInputErr');
        const val = inp ? inp.value.trim() : '';
        if (required && !val) {
          if (errEl) errEl.textContent = 'Kolom ini wajib diisi.';
          inp?.focus();
          return undefined;
        }
        return val;
      }
    }).then((res) => (typeof res === 'string' ? res : null));
  };

  window.swalPromptTableSize = function () {
    return openSwal({
      title: 'Sisipkan Tabel Baru',
      text: 'Atur jumlah kolom dan baris isi tabel yang ingin ditambahkan ke dokumen.',
      icon: 'info',
      confirmText: 'Sisipkan Tabel',
      cancelText: 'Batal',
      confirmTone: 'primary',
      allowBackdropClose: false,
      bodyHtml: `
        <div class="grid-2" style="text-align:left;gap:10px;">
          <div>
            <label for="vxTblCols">Jumlah Kolom (2 sampai 10)</label>
            <input id="vxTblCols" type="number" min="2" max="10" value="4" />
          </div>
          <div>
            <label for="vxTblRows">Jumlah Baris Isi (1 sampai 30)</label>
            <input id="vxTblRows" type="number" min="1" max="30" value="3" />
          </div>
        </div>`,
      onConfirm: (card) => {
        const cols = Math.max(2, Math.min(10, Number(card.querySelector('#vxTblCols')?.value) || 4));
        const rows = Math.max(1, Math.min(30, Number(card.querySelector('#vxTblRows')?.value) || 3));
        return { cols, rows };
      }
    }).then((res) => (res && typeof res === 'object' ? res : null));
  };

  window.swalNotify = function (msg, type = 'info', opts = {}) {
    const isOk = type === 'ok' || type === 'success';
    const isErr = type === 'err' || type === 'error' || type === 'danger';
    const isWarn = type === 'warn' || type === 'warning';

    const icon = isOk ? 'success' : (isErr ? 'error' : (isWarn ? 'warning' : 'info'));
    const title = opts.title || (isOk ? 'Berhasil' : (isErr ? 'Perhatian' : (isWarn ? 'Peringatan' : 'Informasi')));
    const tone = isOk ? 'success' : (isErr ? 'danger' : (isWarn ? 'warning' : 'primary'));
    const timer = opts.timer !== undefined ? opts.timer : (isOk ? 2400 : (isErr ? 0 : 2800));

    return openSwal({
      title,
      text: String(msg || ''),
      detail: opts.detail || '',
      icon,
      confirmText: opts.confirmText || 'OK',
      confirmTone: tone,
      timer,
      allowBackdropClose: true
    });
  };
})();
