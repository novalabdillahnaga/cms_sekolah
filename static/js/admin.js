(() => {
  // 1. Light / Dark Mode Switcher
  const root = document.documentElement;
  const savedTheme = localStorage.getItem('sdn2_theme');
  if (savedTheme === 'dark' || savedTheme === 'light') {
    root.setAttribute('data-theme', savedTheme);
  }
  document.querySelectorAll('[data-theme-toggle]').forEach((btn) => {
    btn.addEventListener('click', () => {
      const next = root.getAttribute('data-theme') === 'dark' ? 'light' : 'dark';
      root.setAttribute('data-theme', next);
      localStorage.setItem('sdn2_theme', next);
    });
  });

  // 2. Sidebar Drawer (Mobile/Tablet) & Collapse Toggle (Desktop)
  const shell = document.getElementById('adminShell');
  const sbToggle = document.getElementById('adminSidebarToggle');
  const sbCollapse = document.getElementById('adminSidebarCollapse');
  const sidebar = document.getElementById('adminSidebar');
  const backdrop = document.getElementById('sidebarBackdrop');

  const closeSidebar = () => {
    sidebar && sidebar.classList.remove('open');
    backdrop && backdrop.classList.remove('open');
  };
  if (sbToggle && sidebar) {
    sbToggle.addEventListener('click', () => {
      if (window.innerWidth < 1200) {
        sidebar.classList.toggle('open');
        backdrop && backdrop.classList.toggle('open');
      } else if (shell) {
        shell.classList.toggle('sidebar-collapsed');
      }
    });
  }
  if (sbCollapse && shell) {
    sbCollapse.addEventListener('click', () => {
      if (window.innerWidth < 1200) closeSidebar();
      else shell.classList.toggle('sidebar-collapsed');
    });
  }
  backdrop && backdrop.addEventListener('click', closeSidebar);

  // 3. Vuexy Pill Tabs
  document.querySelectorAll('[data-tab-group]').forEach((group) => {
    const buttons = group.querySelectorAll('[data-tab-target]');
    const scope = group.parentElement;
    buttons.forEach((btn) => {
      btn.addEventListener('click', () => {
        const targetId = btn.dataset.tabTarget;
        buttons.forEach((b) => b.classList.remove('active'));
        btn.classList.add('active');
        scope.querySelectorAll('.vx-tab-pane').forEach((p) => {
          p.classList.toggle('active', p.id === targetId);
        });
      });
    });
  });

  // 4. SIMBA-Style Vuexy SweetAlert Confirm Popup (Zero External CDN!)
  function showVuexyAlert({ title, text, confirmText = 'Ya, Lanjutkan', cancelText = 'Batal', tone = 'danger' }) {
    return new Promise((resolve) => {
      const backdropEl = document.createElement('div');
      backdropEl.className = 'vx-swal-backdrop';
      const iconBg = tone === 'danger' ? 'var(--vx-danger-soft)' : 'var(--vx-primary-soft)';
      const iconCol = tone === 'danger' ? 'var(--vx-danger)' : 'var(--vx-primary)';
      const btnCls = tone === 'danger' ? 'btn-danger' : 'btn-primary';
      backdropEl.innerHTML = `
        <div class="vx-swal-box" role="dialog" aria-modal="true">
          <div class="vx-swal-icon" style="background:${iconBg};color:${iconCol}">
            <svg width="26" height="26" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="12" y1="8" x2="12" y2="12"/><line x1="12" y1="16" x2="12.01" y2="16"/></svg>
          </div>
          <div class="vx-swal-title">${title}</div>
          <div class="vx-swal-text">${text}</div>
          <div class="vx-swal-actions">
            <button type="button" class="btn btn-outline btn-sm" data-swal-cancel>${cancelText}</button>
            <button type="button" class="btn ${btnCls} btn-sm" data-swal-ok>${confirmText}</button>
          </div>
        </div>
      `;
      const cleanup = (val) => { backdropEl.remove(); resolve(val); };
      backdropEl.querySelector('[data-swal-cancel]').addEventListener('click', () => cleanup(false));
      backdropEl.querySelector('[data-swal-ok]').addEventListener('click', () => cleanup(true));
      backdropEl.addEventListener('click', (e) => { if (e.target === backdropEl) cleanup(false); });
      document.body.appendChild(backdropEl);
    });
  }

  document.querySelectorAll('form[data-confirm]').forEach((form) => {
    form.addEventListener('submit', async (e) => {
      if (form.dataset.confirmed === '1') return;
      e.preventDefault();
      const ok = await showVuexyAlert({
        title: form.dataset.confirmTitle || 'Konfirmasi Tindakan',
        text: form.dataset.confirm || 'Yakin ingin melanjutkan tindakan ini?',
        confirmText: form.dataset.confirmBtn || 'Ya, Lanjutkan',
        tone: form.dataset.confirmTone || 'danger',
      });
      if (ok) {
        form.dataset.confirmed = '1';
        form.submit();
      }
    });
  });

  // 5. SIMBA-Style DataTable Enhancement (Search + Filter + Pagination otomatis)
  document.querySelectorAll('[data-simba-table]').forEach((card) => {
    const tbody = card.querySelector('tbody');
    if (!tbody) return;
    const allRows = Array.from(tbody.querySelectorAll('tr')).filter((r) => !r.dataset.emptyRow);
    if (!allRows.length) return;

    const perPage = parseInt(card.dataset.perPage || '10', 10);
    const searchInput = card.querySelector('[data-dt-search]');
    const filterSelect = card.querySelector('[data-dt-filter]');
    const infoEl = card.querySelector('[data-dt-info]');
    const pagerEl = card.querySelector('[data-dt-pager]');
    let currentPage = 1;

    const render = () => {
      const q = (searchInput?.value || '').trim().toLowerCase();
      const f = (filterSelect?.value || '').trim().toLowerCase();

      const filtered = allRows.filter((row) => {
        const text = row.textContent.toLowerCase();
        const matchQ = !q || text.includes(q);
        const matchF = !f || text.includes(f);
        return matchQ && matchF;
      });

      const total = filtered.length;
      const totalPages = Math.max(1, Math.ceil(total / perPage));
      if (currentPage > totalPages) currentPage = totalPages;
      const start = (currentPage - 1) * perPage;
      const end = Math.min(start + perPage, total);

      allRows.forEach((r) => { r.style.display = 'none'; });
      filtered.slice(start, end).forEach((r) => { r.style.display = ''; });

      if (infoEl) {
        infoEl.textContent = total === 0
          ? 'Tidak ada data yang cocok'
          : `Menampilkan ${start + 1}–${end} dari ${total} data`;
      }
      if (pagerEl) {
        pagerEl.innerHTML = '';
        const prevBtn = document.createElement('button');
        prevBtn.type = 'button';
        prevBtn.className = 'dt-page-btn';
        prevBtn.textContent = '‹';
        prevBtn.disabled = currentPage <= 1;
        prevBtn.onclick = () => { currentPage--; render(); };
        pagerEl.appendChild(prevBtn);

        for (let p = 1; p <= totalPages; p++) {
          if (totalPages > 5 && p > 2 && p < totalPages - 1 && Math.abs(p - currentPage) > 1) continue;
          const b = document.createElement('button');
          b.type = 'button';
          b.className = 'dt-page-btn' + (p === currentPage ? ' active' : '');
          b.textContent = String(p);
          b.onclick = () => { currentPage = p; render(); };
          pagerEl.appendChild(b);
        }

        const nextBtn = document.createElement('button');
        nextBtn.type = 'button';
        nextBtn.className = 'dt-page-btn';
        nextBtn.textContent = '›';
        nextBtn.disabled = currentPage >= totalPages;
        nextBtn.onclick = () => { currentPage++; render(); };
        pagerEl.appendChild(nextBtn);
      }
    };

    searchInput && searchInput.addEventListener('input', () => { currentPage = 1; render(); });
    filterSelect && filterSelect.addEventListener('change', () => { currentPage = 1; render(); });
    render();
  });

  // 6. Kompresi Gambar WebP di Browser Admin (Hemat CPU/RAM STB HG680P)
  async function compressImageToWebP(file, maxWidth = 1600, quality = 0.82) {
    if (!file.type.startsWith('image/') || file.type === 'image/svg+xml') return file;
    const bitmap = await createImageBitmap(file);
    const scale = bitmap.width > maxWidth ? maxWidth / bitmap.width : 1;
    const width = Math.round(bitmap.width * scale);
    const height = Math.round(bitmap.height * scale);

    const canvas = document.createElement('canvas');
    canvas.width = width;
    canvas.height = height;
    const ctx = canvas.getContext('2d');
    ctx.drawImage(bitmap, 0, 0, width, height);
    bitmap.close();

    const blob = await new Promise((resolve) => canvas.toBlob(resolve, 'image/webp', quality));
    if (!blob) return file;
    const baseName = file.name.replace(/\.[^.]+$/, '');
    return new File([blob], `${baseName}.webp`, { type: 'image/webp' });
  }

  document.querySelectorAll('[data-webp-upload]').forEach((input) => {
    input.addEventListener('change', async (e) => {
      const file = e.target.files && e.target.files[0];
      if (!file) return;
      const targetInputId = input.dataset.targetInput;
      const statusEl = document.getElementById(input.dataset.statusEl || '');
      const previewEl = document.getElementById(input.dataset.previewEl || '');
      const csrf = document.querySelector('meta[name="csrf-token"]')?.content || '';

      try {
        if (statusEl) statusEl.textContent = 'Mengompresi gambar ke WebP di browser...';
        const webpFile = await compressImageToWebP(file, 1600, 0.82);
        const formData = new FormData();
        formData.append('file', webpFile);
        formData.append('folder', input.dataset.folder || 'general');

        if (statusEl) statusEl.textContent = `Mengunggah (${Math.round(webpFile.size / 1024)} KB)...`;
        const res = await fetch('/api/v1/admin/media/upload', {
          method: 'POST',
          headers: { 'X-CSRF-Token': csrf },
          body: formData,
        });
        const json = await res.json();
        if (!res.ok) throw new Error(json?.error?.message || 'Gagal mengunggah media');

        const targetEl = document.getElementById(targetInputId);
        if (targetEl) targetEl.value = json.data.url;
        if (previewEl) previewEl.src = json.data.url;
        if (statusEl) statusEl.textContent = `Berhasil (${Math.round(json.data.size_bytes / 1024)} KB): ${json.data.url}`;
      } catch (err) {
        if (statusEl) statusEl.textContent = `Gagal: ${err.message}`;
      }
    });
  });
})();
