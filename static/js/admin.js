(() => {
  // Sidebar Drawer Mobile
  const sbToggle = document.getElementById('adminSidebarToggle');
  const sidebar = document.getElementById('adminSidebar');
  const backdrop = document.getElementById('sidebarBackdrop');
  const closeSidebar = () => {
    sidebar && sidebar.classList.remove('open');
    backdrop && backdrop.classList.remove('open');
  };
  if (sbToggle && sidebar) {
    sbToggle.addEventListener('click', () => {
      sidebar.classList.toggle('open');
      backdrop && backdrop.classList.toggle('open');
    });
  }
  backdrop && backdrop.addEventListener('click', closeSidebar);

  // Vuexy Pill Tabs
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

  // Kompresi Gambar WebP di Browser Admin (Hemat CPU/RAM STB HG680P)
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
        if (statusEl) statusEl.textContent = `Berhasil diunggah (${Math.round(json.data.size_bytes / 1024)} KB): ${json.data.url}`;
      } catch (err) {
        if (statusEl) statusEl.textContent = `Gagal: ${err.message}`;
      }
    });
  });

  document.querySelectorAll('[data-confirm]').forEach((form) => {
    form.addEventListener('submit', (e) => {
      if (!window.confirm(form.dataset.confirm || 'Yakin ingin melanjutkan tindakan ini?')) {
        e.preventDefault();
      }
    });
  });
})();
