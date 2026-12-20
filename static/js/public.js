(() => {
  // 1. Light / Dark Mode Switcher (SIMBA + Vuexy)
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

  // 2. Vuexy Front Offcanvas Mobile/Tablet Drawer
  const toggle = document.getElementById('mobileMenuToggle');
  const closeBtn = document.getElementById('mobileMenuClose');
  const menu = document.getElementById('publicNavMenu');
  const backdrop = document.getElementById('frontDrawerBackdrop');
  const setDrawer = (open) => {
    menu && menu.classList.toggle('open', open);
    backdrop && backdrop.classList.toggle('open', open);
    toggle && toggle.setAttribute('aria-expanded', open ? 'true' : 'false');
    document.body.style.overflow = open ? 'hidden' : '';
  };
  toggle && toggle.addEventListener('click', () => setDrawer(!menu.classList.contains('open')));
  closeBtn && closeBtn.addEventListener('click', () => setDrawer(false));
  backdrop && backdrop.addEventListener('click', () => setDrawer(false));

  // 3. Dropdown toggle for touch/tablet/mobile
  document.querySelectorAll('[data-dropdown-btn]').forEach((btn) => {
    btn.addEventListener('click', (e) => {
      e.preventDefault();
      const li = btn.closest('li');
      const isOpen = li.classList.contains('dd-open');
      document.querySelectorAll('.pub-menu > li.dd-open').forEach((el) => el.classList.remove('dd-open'));
      if (!isOpen) li.classList.add('dd-open');
    });
  });
  document.addEventListener('click', (e) => {
    if (!e.target.closest('.pub-menu')) {
      document.querySelectorAll('.pub-menu > li.dd-open').forEach((el) => el.classList.remove('dd-open'));
    }
  });

  // 4. Vuexy FAQ Accordion
  document.querySelectorAll('[data-acc-trigger]').forEach((btn) => {
    btn.addEventListener('click', () => {
      const item = btn.closest('.vx-acc-item');
      const group = item.parentElement;
      const wasOpen = item.classList.contains('open');
      group.querySelectorAll('.vx-acc-item.open').forEach((el) => el.classList.remove('open'));
      if (!wasOpen) item.classList.add('open');
    });
  });

  // 5. Lightbox Galeri
  document.querySelectorAll('[data-lightbox]').forEach((img) => {
    img.style.cursor = 'zoom-in';
    img.addEventListener('click', () => {
      const overlay = document.createElement('div');
      overlay.style.cssText = 'position:fixed;inset:0;z-index:999;background:rgba(20,18,34,0.88);display:grid;place-items:center;padding:1.25rem;cursor:zoom-out;';
      const figure = document.createElement('figure');
      figure.style.cssText = 'margin:0;max-width:920px;text-align:center;';
      const fullImg = document.createElement('img');
      fullImg.src = img.dataset.lightbox || img.src;
      fullImg.alt = img.alt || '';
      fullImg.style.cssText = 'max-height:80vh;border-radius:10px;background:#fff;box-shadow:0 20px 50px rgba(0,0,0,0.45);margin:0 auto;';
      figure.appendChild(fullImg);
      if (img.dataset.caption) {
        const cap = document.createElement('figcaption');
        cap.textContent = img.dataset.caption;
        cap.style.cssText = 'color:#eef;margin-top:0.65rem;font-size:13px;';
        figure.appendChild(cap);
      }
      overlay.appendChild(figure);
      overlay.addEventListener('click', () => overlay.remove());
      document.body.appendChild(overlay);
    });
  });

  // 6. SIMBA DataTable Search & Pagination on Public Pages (Pusat Unduhan)
  document.querySelectorAll('[data-simba-table]').forEach((card) => {
    const tbody = card.querySelector('tbody');
    if (!tbody) return;
    const allRows = Array.from(tbody.querySelectorAll('tr')).filter((r) => !r.dataset.emptyRow);
    if (!allRows.length) return;
    const perPage = parseInt(card.dataset.perPage || '10', 10);
    const searchInput = card.querySelector('[data-dt-search]');
    const infoEl = card.querySelector('[data-dt-info]');
    const pagerEl = card.querySelector('[data-dt-pager]');
    let currentPage = 1;
    const render = () => {
      const q = (searchInput?.value || '').trim().toLowerCase();
      const filtered = allRows.filter((r) => !q || r.textContent.toLowerCase().includes(q));
      const total = filtered.length;
      const totalPages = Math.max(1, Math.ceil(total / perPage));
      if (currentPage > totalPages) currentPage = totalPages;
      const start = (currentPage - 1) * perPage;
      const end = Math.min(start + perPage, total);
      allRows.forEach((r) => { r.style.display = 'none'; });
      filtered.slice(start, end).forEach((r) => { r.style.display = ''; });
      if (infoEl) infoEl.textContent = total === 0 ? 'Tidak ada dokumen yang cocok' : `Menampilkan ${start + 1}–${end} dari ${total} dokumen`;
      if (pagerEl) {
        pagerEl.innerHTML = '';
        for (let p = 1; p <= totalPages; p++) {
          const b = document.createElement('button');
          b.type = 'button';
          b.className = 'dt-page-btn' + (p === currentPage ? ' active' : '');
          b.textContent = String(p);
          b.onclick = () => { currentPage = p; render(); };
          pagerEl.appendChild(b);
        }
      }
    };
    searchInput && searchInput.addEventListener('input', () => { currentPage = 1; render(); });
    render();
  });
})();
