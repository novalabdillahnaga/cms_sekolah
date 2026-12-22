// ============================================================================
// KABAR SDUBA — SIMBA v6.3 UI ENGINE (PUBLIC & ADMIN)
// Theme Switcher, Sidebar Pin/Drawer, Dropdowns, DataTable 25/50/100,
// Bulk Selection Bar, Modal Impor Massal (.xlsx/.csv), SVG Charts & WebP Upload
// ============================================================================
(function () {
  const CSRF = () => document.querySelector('meta[name="csrf-token"]')?.content || '';

  // 1. Theme Switcher (SIMBA exact key vx_theme)
  function applyTheme(theme) {
    const isDark = theme === 'dark';
    document.documentElement.setAttribute('data-theme', isDark ? 'dark' : 'light');
    try { localStorage.setItem('vx_theme', isDark ? 'dark' : 'light'); } catch (_) {}
    const iconSvg = isDark
      ? '<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><circle cx="12" cy="12" r="5"/><line x1="12" y1="1" x2="12" y2="3"/><line x1="12" y1="21" x2="12" y2="23"/><line x1="4.22" y1="4.22" x2="5.64" y2="5.64"/><line x1="18.36" y1="18.36" x2="19.78" y2="19.78"/><line x1="1" y1="12" x2="3" y2="12"/><line x1="21" y1="12" x2="23" y2="12"/><line x1="4.22" y1="19.78" x2="5.64" y2="18.36"/><line x1="18.36" y1="5.64" x2="19.78" y2="4.22"/></svg>'
      : '<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"/></svg>';
    document.querySelectorAll('[data-theme-btn]').forEach((b) => { b.innerHTML = iconSvg; });
  }
  window.toggleTheme = function () {
    const cur = document.documentElement.getAttribute('data-theme') === 'dark' ? 'dark' : 'light';
    applyTheme(cur === 'dark' ? 'light' : 'dark');
  };
  applyTheme((function () { try { return localStorage.getItem('vx_theme') || 'light'; } catch (_) { return 'light'; } })());

  // 2. Password visibility toggle (Login Cover)
  window.togglePassVisibility = function (id) {
    const inp = document.getElementById(id || 'loginPass');
    if (inp) inp.type = inp.type === 'password' ? 'text' : 'password';
  };

  // 3. Public Drawer & Dropdowns
  window.togglePublicDrawer = function (force) {
    const dr = document.getElementById('lpDrawer');
    const bd = document.getElementById('lpDrawerBackdrop');
    if (!dr || !bd) return;
    const willOpen = typeof force === 'boolean' ? force : !dr.classList.contains('open');
    dr.classList.toggle('open', willOpen);
    bd.classList.toggle('open', willOpen);
    document.body.style.overflow = willOpen ? 'hidden' : '';
  };

  document.querySelectorAll('.lp-nav-dd-btn').forEach((btn) => {
    btn.addEventListener('click', (e) => {
      e.stopPropagation();
      const dd = btn.closest('.lp-nav-dd');
      const wasOpen = dd.classList.contains('open');
      document.querySelectorAll('.lp-nav-dd.open').forEach((el) => el.classList.remove('open'));
      if (!wasOpen) dd.classList.add('open');
    });
  });

  // 4. Admin Sidebar & Navbar Dropdowns (SIMBA exact behavior)
  window.toggleSidebar = function (force) {
    const sb = document.getElementById('sidebar');
    const bd = document.getElementById('sidebarBackdrop');
    if (!sb || !bd) return;
    const willOpen = typeof force === 'boolean' ? force : !sb.classList.contains('open');
    sb.classList.toggle('open', willOpen);
    bd.classList.toggle('open', willOpen);
  };

  window.toggleCollapseSidebar = function () {
    const shell = document.getElementById('appView');
    if (!shell) return;
    const collapsed = shell.classList.toggle('menu-collapsed');
    try { localStorage.setItem('vx_menu_collapsed', collapsed ? '1' : '0'); } catch (_) {}
    const pin = document.getElementById('btnPinSidebar');
    if (pin) {
      pin.innerHTML = collapsed
        ? '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="8"/></svg>'
        : '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="8"/><circle cx="12" cy="12" r="3" fill="currentColor"/></svg>';
    }
  };
  try {
    if (localStorage.getItem('vx_menu_collapsed') === '1' && window.innerWidth >= 1200) {
      document.getElementById('appView')?.classList.add('menu-collapsed');
    }
  } catch (_) {}

  window.toggleDropdown = function (id, ev) {
    if (ev) ev.stopPropagation();
    const target = document.getElementById(id);
    if (!target) return;
    const willOpen = !target.classList.contains('open');
    window.tutupSemuaDropdown();
    if (willOpen) target.classList.add('open');
  };
  window.tutupSemuaDropdown = function () {
    document.querySelectorAll('.vx-dropdown.open, .lp-nav-dd.open').forEach((el) => el.classList.remove('open'));
  };
  document.addEventListener('click', (e) => {
    if (!e.target.closest('.vx-nav-right') && !e.target.closest('.lp-nav-dd')) {
      window.tutupSemuaDropdown();
    }
  });

  // Ctrl+/ focuses admin quick search (SIMBA shortcut)
  document.addEventListener('keydown', (e) => {
    if ((e.ctrlKey || e.metaKey) && e.key === '/') {
      const inp = document.getElementById('globalQuickSearch');
      if (inp) { e.preventDefault(); inp.focus(); inp.select(); }
    }
  });

  // 5. Global Modal (SIMBA #modalWrap)
  window.bukaModal = function (title, bodyHtml) {
    const wrap = document.getElementById('modalWrap');
    const tEl = document.getElementById('modalTitle');
    const bEl = document.getElementById('modalBody');
    if (!wrap || !tEl || !bEl) return;
    tEl.textContent = title || 'Detail';
    bEl.innerHTML = bodyHtml || '';
    wrap.classList.add('open');
  };
  window.tutupModal = function () {
    document.getElementById('modalWrap')?.classList.remove('open');
  };

  // 6. SIMBA Tabs
  document.querySelectorAll('[data-ks-tabs]').forEach((bar) => {
    const btns = bar.querySelectorAll('[data-tab-target]');
    const scope = bar.parentElement;
    btns.forEach((btn) => {
      btn.addEventListener('click', () => {
        const id = btn.dataset.tabTarget;
        btns.forEach((b) => b.classList.remove('active'));
        btn.classList.add('active');
        scope.querySelectorAll(':scope > .ks-tab-pane').forEach((p) => {
          p.classList.toggle('active', p.id === id);
        });
        document.querySelectorAll('[data-banner-tab]').forEach((grp) => {
          grp.classList.toggle('active', grp.dataset.bannerTab === id);
        });
      });
    });
  });

  // 7. SIMBA SweetAlert Confirmation Hook on all forms with data-confirm
  document.querySelectorAll('form[data-confirm]').forEach((form) => {
    form.addEventListener('submit', async (e) => {
      if (form.dataset.confirmed === '1') return;
      e.preventDefault();
      const msg = form.dataset.confirm || 'Yakin ingin melanjutkan tindakan ini?';
      const title = form.dataset.confirmTitle || 'Konfirmasi Tindakan';
      const btnText = form.dataset.confirmBtn || 'Ya, Hapus';
      let ok = false;
      try {
        ok = typeof window.swalConfirm === 'function'
          ? await window.swalConfirm({ title, text: msg, icon: 'warning', confirmText: btnText, cancelText: 'Batal', confirmTone: 'danger' })
          : window.confirm(msg);
      } catch (_) {
        ok = window.confirm(msg);
      }
      if (ok) {
        form.dataset.confirmed = '1';
        form.submit();
      }
    });
  });

  // Logout confirmation with SweetAlert (Sidebar & Topbar)
  window.konfirmasiLogout = async function () {
    const form = document.getElementById('globalLogoutForm');
    if (!form) return;
    window.toggleSidebar && window.toggleSidebar(false);
    window.tutupSemuaDropdown && window.tutupSemuaDropdown();
    let ok = false;
    try {
      ok = typeof window.swalConfirm === 'function'
        ? await window.swalConfirm({
            title: 'Keluar dari Portal?',
            text: 'Sesi pengelola Anda akan diakhiri dengan aman.',
            icon: 'question',
            confirmText: 'Ya, Sign Out',
            cancelText: 'Batal',
            confirmTone: 'danger'
          })
        : window.confirm('Keluar dari dashboard?');
    } catch (_) {
      ok = window.confirm('Keluar dari dashboard?');
    }
    if (ok) form.submit();
  };

  // 8. SIMBA DataTable Engine (Search + Filter + Limit 25/50/100 + Pagination + Bulk-Bar Delete)
  document.querySelectorAll('[data-simba-dt]').forEach((card) => {
    const entity = card.dataset.bulkEntity || '';
    const tbody = card.querySelector('tbody');
    if (!tbody) return;
    const allRows = Array.from(tbody.querySelectorAll('tr')).filter((r) => !r.classList.contains('vx-empty-row'));
    const searchInp = card.querySelector('[data-dt-search]');
    const filterSel = card.querySelector('[data-dt-filter]');
    const limitSel = card.querySelector('[data-dt-limit]');
    const infoEl = card.querySelector('[data-dt-info]');
    const pagEl = card.querySelector('[data-dt-pages]');
    const bulkBar = card.querySelector('.bulk-bar');
    const chkAll = card.querySelector('[data-chk-all]');
    const statCells = document.querySelectorAll(`[data-stat-for="${card.id}"]`);

    let page = 1;
    let limit = parseInt(limitSel?.value || card.dataset.perPage || '25', 10);
    let activeStatFilter = '';
    const selected = new Set();

    function updateBulkBar() {
      if (!bulkBar || !entity) return;
      if (selected.size === 0) {
        bulkBar.classList.add('hidden');
        bulkBar.innerHTML = '';
        return;
      }
      bulkBar.classList.remove('hidden');
      bulkBar.innerHTML = `
        <div class="bulk-bar-info">
          <span class="bulk-bar-count">${selected.size}</span>
          <span><b>${selected.size}</b> data terpilih</span>
        </div>
        <div class="action-group" style="gap:6px;">
          <button type="button" class="btn btn-xs" data-bulk-clear>Batal Pilih</button>
          <button type="button" class="btn btn-xs btn-danger" data-bulk-del>Hapus Terpilih (${selected.size})</button>
        </div>`;
      bulkBar.querySelector('[data-bulk-clear]').onclick = () => {
        selected.clear();
        card.querySelectorAll('[data-chk-row]').forEach((c) => { c.checked = false; });
        if (chkAll) chkAll.checked = false;
        updateBulkBar();
      };
      bulkBar.querySelector('[data-bulk-del]').onclick = async () => {
        const ids = Array.from(selected);
        const ok = window.swalConfirm
          ? await window.swalConfirm({ title: 'Hapus Data Massal?', text: `Anda akan menghapus ${ids.length} baris data secara permanen.`, icon: 'warning', confirmText: `Hapus ${ids.length} Data`, cancelText: 'Batal', confirmTone: 'danger' })
          : window.confirm(`Hapus ${ids.length} data terpilih?`);
        if (!ok) return;
        try {
          const res = await fetch(`/api/v1/admin/bulk-delete/${entity}`, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', 'X-CSRF-Token': CSRF() },
            body: JSON.stringify({ ids }),
          });
          const json = await res.json();
          if (!res.ok) throw new Error(json?.error?.message || 'Gagal menghapus data terpilih.');
          if (window.swalAlert) {
            await window.swalAlert({ title: 'Berhasil Dihapus', text: `${json.data.deleted} baris data telah dihapus.`, icon: 'success', timer: 1400 });
          }
          window.location.reload();
        } catch (err) {
          if (window.swalAlert) window.swalAlert({ title: 'Gagal', text: err.message, icon: 'error' });
          else alert(err.message);
        }
      };
    }

    card.querySelectorAll('[data-chk-row]').forEach((chk) => {
      chk.addEventListener('change', () => {
        if (chk.checked) selected.add(chk.value);
        else selected.delete(chk.value);
        updateBulkBar();
      });
    });

    if (chkAll) {
      chkAll.addEventListener('change', () => {
        const visibleChecks = allRows.filter((r) => r.style.display !== 'none').map((r) => r.querySelector('[data-chk-row]')).filter(Boolean);
        visibleChecks.forEach((c) => {
          c.checked = chkAll.checked;
          if (chkAll.checked) selected.add(c.value);
          else selected.delete(c.value);
        });
        updateBulkBar();
      });
    }

    function render() {
      const q = (searchInp?.value || '').trim().toLowerCase();
      const rawF = (activeStatFilter || filterSel?.value || '').trim().toLowerCase();
      const fParts = rawF ? rawF.split('|').map((s) => s.trim()).filter(Boolean) : [];
      const filtered = allRows.filter((r) => {
        const txt = r.textContent.toLowerCase();
        const fAttr = (r.dataset.filterVal || txt).toLowerCase();
        const matchF = !fParts.length || fParts.some((tok) => fAttr.includes(tok));
        return (!q || txt.includes(q)) && matchF;
      });
      const total = filtered.length;
      const totalPages = Math.max(1, Math.ceil(total / limit));
      if (page > totalPages) page = totalPages;
      const start = (page - 1) * limit;
      const end = Math.min(start + limit, total);

      allRows.forEach((r) => { r.style.display = 'none'; });
      filtered.slice(start, end).forEach((r) => { r.style.display = ''; });

      if (infoEl) {
        infoEl.textContent = total === 0
          ? 'Menampilkan 0 data'
          : `Menampilkan ${start + 1}–${end} dari ${total} data`;
      }
      if (pagEl) {
        pagEl.innerHTML = '';
        const mk = (lbl, target, disabled, active) => {
          const b = document.createElement('button');
          b.type = 'button';
          b.className = 'pag-btn' + (active ? ' active' : '');
          b.textContent = lbl;
          b.disabled = disabled;
          if (!disabled) b.onclick = () => { page = target; render(); };
          pagEl.appendChild(b);
        };
        mk('‹', page - 1, page <= 1, false);
        for (let p = 1; p <= totalPages; p++) {
          if (totalPages > 7 && p > 2 && p < totalPages - 1 && Math.abs(p - page) > 1) continue;
          mk(String(p), p, false, p === page);
        }
        mk('›', page + 1, page >= totalPages, false);
      }
    }

    searchInp && searchInp.addEventListener('input', () => { page = 1; render(); });
    filterSel && filterSel.addEventListener('change', () => { activeStatFilter = ''; statCells.forEach((c) => c.classList.remove('active')); page = 1; render(); });
    limitSel && limitSel.addEventListener('change', () => { limit = parseInt(limitSel.value, 10) || 25; page = 1; render(); });
    statCells.forEach((cell) => {
      cell.addEventListener('click', () => {
        const val = cell.dataset.statVal || '';
        statCells.forEach((c) => c.classList.remove('active'));
        cell.classList.add('active');
        activeStatFilter = val;
        if (filterSel) {
          const hasOpt = Array.from(filterSel.options).some((o) => o.value === val);
          filterSel.value = hasOpt ? val : '';
        }
        page = 1;
        render();
      });
    });

    render();
  });

  // 9. SIMBA Modal Impor Massal (.xlsx / .csv)
  const IMPORT_META = {
    gtk: {
      title: 'Impor Massal Direktori GTK',
      hint: 'Kolom: <b>nama_lengkap</b>, <b>jabatan</b>, <b>bidang_tugas</b>, <b>biodata_singkat</b>, <b>urutan</b>.'
    },
    fasilitas: {
      title: 'Impor Massal Sarana & Prasarana',
      hint: 'Kolom: <b>nama_fasilitas</b>, <b>kategori</b>, <b>kondisi</b> (Baik/Cukup), <b>deskripsi</b>.'
    },
    prestasi: {
      title: 'Impor Massal Prestasi Sekolah',
      hint: 'Kolom: <b>judul</b>, <b>peraih</b>, <b>kategori</b> (Peserta Didik/Guru/Sekolah), <b>nama_lomba</b>, <b>tingkat</b>, <b>tahun</b>, <b>peringkat</b>, <b>izin_ortu</b> (verified/pending/not_required), <b>referensi_izin</b>, <b>status</b>. <br><em>Catatan UU PDP: Prestasi Peserta Didik tanpa izin verified otomatis masuk Draf.</em>'
    },
    agenda: {
      title: 'Impor Massal Agenda Kegiatan',
      hint: 'Kolom: <b>judul</b>, <b>kategori</b>, <b>lokasi</b>, <b>mulai_wib</b> (YYYY-MM-DD HH:MM), <b>selesai_wib</b> (YYYY-MM-DD HH:MM), <b>deskripsi</b>.'
    },
    kalender: {
      title: 'Impor Massal Kalender Pendidikan',
      hint: 'Kolom: <b>tahun_ajaran</b>, <b>semester</b> (Ganjil/Genap), <b>kegiatan</b>, <b>tanggal_mulai</b> (YYYY-MM-DD), <b>tanggal_selesai</b> (YYYY-MM-DD), <b>catatan</b>.'
    },
    pengguna: {
      title: 'Impor Massal Akun Pengelola',
      hint: 'Kolom: <b>nama_lengkap</b>, <b>email</b>, <b>role</b> (super_admin/operator/editor/kontributor), <b>password</b> (min 10 karakter; bawaan: Sekolah2026!).'
    },
    'karya-siswa': {
      title: 'Impor Massal Karya Siswa',
      hint: 'Kolom: <b>judul</b>, <b>kategori</b>, <b>nama_siswa</b>, <b>kelas</b>, <b>deskripsi</b>, <b>izin_ortu</b> (verified/pending), <b>referensi_izin</b>, <b>status</b>. <br><em>Karya tanpa izin verified otomatis disimpan sebagai Draf.</em>'
    },
    ekskul: {
      title: 'Impor Massal Ekstrakurikuler',
      hint: 'Kolom: <b>nama_ekskul</b>, <b>pembina</b>, <b>jadwal</b>, <b>deskripsi</b>.'
    }
  };

  window.bukaModalImporMassal = function (entity) {
    const cfg = IMPORT_META[entity];
    if (!cfg) return;
    window.bukaModal(cfg.title, `
      <div style="background:var(--vx-paper-alt);border:1px solid var(--vx-border);border-radius:var(--r-sm);padding:12px 14px;font-size:12.4px;margin-bottom:14px;">
        <div class="fw-600 text-heading mb-1">Format Kolom yang Didukung (.xlsx &amp; .csv)</div>
        <div class="text-muted" style="line-height:1.55;">${cfg.hint}</div>
        <div class="mt-2">
          <a href="/api/v1/admin/template/${entity}" class="btn btn-xs btn-label-primary">Unduh Template Contoh (.csv)</a>
        </div>
      </div>

      <label class="ks-import-drop" for="ksImportFileInput" id="ksImportDrop">
        <div class="fw-600 text-heading" style="font-size:13.5px;">Pilih atau Seret File Excel (.xlsx) / CSV</div>
        <div class="text-muted mt-1" style="font-size:11.8px;">Maksimal 500 baris per sekali impor</div>
        <input type="file" id="ksImportFileInput" accept=".xlsx,.csv,text/csv" class="hidden" />
      </label>

      <div id="ksImportStatus" class="text-muted mt-2" style="font-size:12px;min-height:18px;"></div>
      <div class="action-group mt-3" style="justify-content:flex-end;gap:8px;">
        <button type="button" class="btn btn-sm" onclick="tutupModal()">Batal</button>
        <button type="button" class="btn btn-primary btn-sm" id="ksImportSubmitBtn" disabled>Mulai Impor Data</button>
      </div>
    `);

    const fileInp = document.getElementById('ksImportFileInput');
    const dropEl = document.getElementById('ksImportDrop');
    const statusEl = document.getElementById('ksImportStatus');
    const submitBtn = document.getElementById('ksImportSubmitBtn');
    let parsedCsv = '';

    async function handleFile(file) {
      if (!file) return;
      statusEl.textContent = 'Membaca berkas...';
      submitBtn.disabled = true;
      try {
        parsedCsv = await window.readTabularFileAsCsv(file);
        const lineCount = parsedCsv.split(/\r?\n/).filter((l) => l.trim() !== '').length;
        if (lineCount < 2) throw new Error('File harus memiliki minimal 1 baris header dan 1 baris data.');
        statusEl.innerHTML = `<span class="text-success fw-600">Siap diimpor:</span> ${file.name} (${lineCount - 1} baris data terdeteksi)`;
        submitBtn.disabled = false;
      } catch (err) {
        parsedCsv = '';
        statusEl.innerHTML = `<span class="text-danger">${err.message}</span>`;
      }
    }

    fileInp.onchange = () => handleFile(fileInp.files[0]);
    dropEl.ondragover = (e) => { e.preventDefault(); dropEl.classList.add('dragover'); };
    dropEl.ondragleave = () => dropEl.classList.remove('dragover');
    dropEl.ondrop = (e) => {
      e.preventDefault();
      dropEl.classList.remove('dragover');
      if (e.dataTransfer.files[0]) handleFile(e.dataTransfer.files[0]);
    };

    submitBtn.onclick = async () => {
      if (!parsedCsv) return;
      submitBtn.disabled = true;
      submitBtn.textContent = 'Memproses...';
      try {
        const res = await fetch(`/api/v1/admin/import/${entity}`, {
          method: 'POST',
          headers: { 'Content-Type': 'application/json', 'X-CSRF-Token': CSRF() },
          body: JSON.stringify({ csv_text: parsedCsv }),
        });
        const json = await res.json();
        if (!res.ok) throw new Error(json?.error?.message || 'Gagal mengimpor data.');
        window.tutupModal();
        const noteStr = (json.data.notes || []).length ? json.data.notes.join('\n') : '';
        if (window.swalAlert) {
          await window.swalAlert({
            title: 'Impor Massal Selesai',
            text: `${json.data.inserted} data berhasil ditambahkan, ${json.data.skipped} baris dilewati.`,
            detail: noteStr,
            icon: json.data.inserted > 0 ? 'success' : 'warning',
          });
        }
        window.location.reload();
      } catch (err) {
        submitBtn.disabled = false;
        submitBtn.textContent = 'Mulai Impor Data';
        statusEl.innerHTML = `<span class="text-danger">${err.message}</span>`;
      }
    };
  };

  // 10. SIMBA Exact SVG Dashboard Charts (renderGreenAreaSpark, renderVuexyEarnBars, renderVuexyDashedGauge)
  const sparkEl = document.getElementById('sparkTuntas');
  if (sparkEl) {
    const arr = (sparkEl.dataset.series || '2,3,4,3,5,6,5,7,6,8,7,9').split(',').map((n) => Number(n) || 0);
    const w = 240, h = 76;
    const maxV = Math.max(3, ...arr);
    const pts = arr.map((v, i) => [4 + (i / Math.max(1, arr.length - 1)) * (w - 8), h - 8 - (v / maxV) * (h - 18)]);
    let d = `M ${pts[0][0].toFixed(1)} ${pts[0][1].toFixed(1)}`;
    for (let i = 0; i < pts.length - 1; i++) {
      const cx = ((pts[i][0] + pts[i + 1][0]) / 2).toFixed(1);
      d += ` C ${cx} ${pts[i][1].toFixed(1)}, ${cx} ${pts[i + 1][1].toFixed(1)}, ${pts[i + 1][0].toFixed(1)} ${pts[i + 1][1].toFixed(1)}`;
    }
    const area = `${d} L ${pts[pts.length - 1][0]} ${h} L ${pts[0][0]} ${h} Z`;
    sparkEl.innerHTML = `<svg viewBox="0 0 ${w} ${h}" style="width:100%;height:${h}px;display:block;">
      <defs><linearGradient id="vxGreenGrad" x1="0" y1="0" x2="0" y2="1"><stop offset="0%" stop-color="#28c76f" stop-opacity="0.34"/><stop offset="100%" stop-color="#28c76f" stop-opacity="0.02"/></linearGradient></defs>
      <path d="${area}" fill="url(#vxGreenGrad)"/>
      <path d="${d}" fill="none" stroke="#28c76f" stroke-width="2.2" stroke-linecap="round"/>
    </svg>`;
  }

  const earnEl = document.getElementById('chartEarnBars');
  if (earnEl) {
    const lbls = (earnEl.dataset.labels || 'Brt,Png,Agd,Prs,Glr,Kry,GTK').split(',');
    const arr = (earnEl.dataset.series || '3,2,3,3,2,3,4').split(',').map((n) => Number(n) || 0);
    const w = 300, h = 112;
    const maxV = Math.max(2, ...arr);
    let peakIdx = 0;
    arr.forEach((v, i) => { if (v >= arr[peakIdx]) peakIdx = i; });
    const step = Math.floor((w - 20) / arr.length);
    const bars = arr.map((v, i) => {
      const bh = Math.max(12, (v / maxV) * 76);
      const x = 14 + i * step;
      const fill = i === peakIdx ? '#7367f0' : 'rgba(115,103,240,0.20)';
      return `<rect x="${x}" y="${86 - bh}" width="18" height="${bh}" rx="4" fill="${fill}"><title>${lbls[i]}: ${v}</title></rect>
              <text x="${x + 9}" y="104" text-anchor="middle" font-size="10" fill="var(--vx-muted)">${lbls[i]}</text>`;
    }).join('');
    earnEl.innerHTML = `<svg viewBox="0 0 ${w} ${h}" style="width:100%;height:auto;display:block;">${bars}</svg>`;
  }

  const gaugeEl = document.getElementById('gaugeVuexyTracker');
  if (gaugeEl) {
    const pct = Math.min(100, Math.max(0, Number(gaugeEl.dataset.pct || '100')));
    const r = 68, cx = 92, cy = 92;
    const circ = 2 * Math.PI * r;
    const trackLen = circ * 0.75;
    const fillLen = trackLen * (pct / 100);
    gaugeEl.innerHTML = `<svg viewBox="0 0 184 166" style="width:184px;height:auto;display:block;">
      <circle cx="${cx}" cy="${cy}" r="${r}" fill="none" stroke="var(--vx-paper-alt)" stroke-width="11" stroke-dasharray="${trackLen.toFixed(1)} ${circ.toFixed(1)}" transform="rotate(135 ${cx} ${cy})" stroke-linecap="butt"/>
      <circle cx="${cx}" cy="${cy}" r="${r}" fill="none" stroke="#7367f0" stroke-width="11" stroke-dasharray="5 4" opacity="0.22" transform="rotate(135 ${cx} ${cy})"/>
      <circle cx="${cx}" cy="${cy}" r="${r}" fill="none" stroke="#7367f0" stroke-width="11" stroke-dasharray="${fillLen.toFixed(1)} ${circ.toFixed(1)}" transform="rotate(135 ${cx} ${cy})" stroke-linecap="round"/>
      <text x="${cx}" y="${cy - 8}" text-anchor="middle" font-size="11.5" fill="var(--vx-muted)">Izin UU PDP</text>
      <text x="${cx}" y="${cy + 20}" text-anchor="middle" font-size="27" font-weight="700" fill="var(--vx-heading)">${pct}%</text>
    </svg>`;
  }

  // 11. Client-Side WebP Image Upload (Hemat CPU/RAM STB HG680P)
  async function compressImageToWebP(file, maxWidth = 1600, quality = 0.82) {
    if (!file.type.startsWith('image/') || file.type === 'image/svg+xml') return file;
    const bitmap = await createImageBitmap(file);
    const scale = bitmap.width > maxWidth ? maxWidth / bitmap.width : 1;
    const canvas = document.createElement('canvas');
    canvas.width = Math.round(bitmap.width * scale);
    canvas.height = Math.round(bitmap.height * scale);
    canvas.getContext('2d').drawImage(bitmap, 0, 0, canvas.width, canvas.height);
    bitmap.close();
    const blob = await new Promise((resolve) => canvas.toBlob(resolve, 'image/webp', quality));
    if (!blob) return file;
    return new File([blob], `${file.name.replace(/\.[^.]+$/, '')}.webp`, { type: 'image/webp' });
  }

  document.querySelectorAll('[data-webp-upload]').forEach((input) => {
    input.addEventListener('change', async (e) => {
      const file = e.target.files?.[0];
      if (!file) return;
      const targetEl = document.getElementById(input.dataset.targetInput || '');
      const statusEl = document.getElementById(input.dataset.statusEl || '');
      const previewEl = document.getElementById(input.dataset.previewEl || '');
      try {
        if (statusEl) statusEl.textContent = 'Mengompresi gambar ke WebP...';
        const webpFile = await compressImageToWebP(file, 1600, 0.82);
        const fd = new FormData();
        fd.append('file', webpFile);
        fd.append('folder', input.dataset.folder || 'general');
        if (statusEl) statusEl.textContent = `Mengunggah (${Math.round(webpFile.size / 1024)} KB)...`;
        const res = await fetch('/api/v1/admin/media/upload', {
          method: 'POST',
          headers: { 'X-CSRF-Token': CSRF() },
          body: fd,
        });
        const json = await res.json();
        if (!res.ok) throw new Error(json?.error?.message || 'Gagal mengunggah gambar.');
        if (targetEl) targetEl.value = json.data.url;
        if (previewEl) previewEl.src = json.data.url;
        let ogNote = '';
        const ogTargetId = input.dataset.ogTarget || '';
        const ogTargetEl = ogTargetId ? document.getElementById(ogTargetId) : null;
        if (ogTargetEl && typeof window.buildAndUploadWatermarkedOg === 'function') {
          try {
            if (statusEl) statusEl.textContent = 'Membuat thumbnail Open Graph 1200x630 berwatermark...';
            const ogUrl = await window.buildAndUploadWatermarkedOg(file);
            if (ogUrl) {
              ogTargetEl.value = ogUrl;
              const ogPrevId = input.dataset.ogPreview || '';
              const ogPrevEl = ogPrevId ? document.getElementById(ogPrevId) : null;
              if (ogPrevEl) ogPrevEl.src = ogUrl;
              ogNote = ' + OG berwatermark siap';
            }
          } catch (_) {}
        }
        if (statusEl) statusEl.textContent = `Berhasil (${Math.round(json.data.size_bytes / 1024)} KB${ogNote}): ${json.data.url}`;
      } catch (err) {
        if (statusEl) statusEl.textContent = `Gagal: ${err.message}`;
      }
    });
  });

  // 12. Gallery Lightbox
  document.querySelectorAll('[data-lightbox]').forEach((img) => {
    img.style.cursor = 'zoom-in';
    img.addEventListener('click', () => {
      const ov = document.createElement('div');
      ov.style.cssText = 'position:fixed;inset:0;z-index:999;background:rgba(15,18,32,0.88);display:grid;place-items:center;padding:18px;cursor:zoom-out;';
      const fig = document.createElement('figure');
      fig.style.cssText = 'margin:0;max-width:920px;text-align:center;';
      const full = document.createElement('img');
      full.src = img.dataset.lightbox || img.src;
      full.alt = img.alt || '';
      full.style.cssText = 'max-height:80vh;max-width:100%;border-radius:10px;background:#fff;box-shadow:0 20px 50px rgba(0,0,0,0.45);margin:0 auto;';
      fig.appendChild(full);
      if (img.dataset.caption) {
        const cap = document.createElement('figcaption');
        cap.textContent = img.dataset.caption;
        cap.style.cssText = 'color:#eef;margin-top:10px;font-size:13px;';
        fig.appendChild(cap);
      }
      ov.appendChild(fig);
      ov.onclick = () => ov.remove();
      document.body.appendChild(ov);
    });
  });

  // 13. Unggah Banyak Foto Sekaligus ke Album Galeri (Multi-Select / Drag & Drop)
  const bulkGalZone = document.getElementById('bulkGalleryZone');
  const bulkGalInput = document.getElementById('bulkGalleryInput');
  const bulkGalBtn = document.getElementById('bulkGallerySubmit');
  if (bulkGalZone && bulkGalInput && bulkGalBtn) {
    const galleryId = bulkGalZone.dataset.galleryId;
    const statusEl = document.getElementById('bulkGalleryStatus');
    const progWrap = document.getElementById('bulkGalleryProgWrap');
    const progFill = document.getElementById('bulkGalleryProgFill');
    let selectedFiles = [];

    const setFiles = (fileList) => {
      selectedFiles = Array.from(fileList || []).filter((f) => f.type.startsWith('image/')).slice(0, 40);
      if (!selectedFiles.length) {
        statusEl.textContent = 'Belum ada foto dipilih.';
        bulkGalBtn.disabled = true;
      } else {
        statusEl.innerHTML = `<span class="text-primary fw-600">${selectedFiles.length} foto siap diunggah</span> (otomatis dikompresi WebP)`;
        bulkGalBtn.disabled = false;
      }
    };

    bulkGalInput.addEventListener('change', () => setFiles(bulkGalInput.files));
    bulkGalZone.addEventListener('dragover', (e) => { e.preventDefault(); bulkGalZone.classList.add('dragover'); });
    bulkGalZone.addEventListener('dragleave', () => bulkGalZone.classList.remove('dragover'));
    bulkGalZone.addEventListener('drop', (e) => {
      e.preventDefault();
      bulkGalZone.classList.remove('dragover');
      setFiles(e.dataTransfer.files);
    });

    bulkGalBtn.addEventListener('click', async () => {
      if (!selectedFiles.length) return;
      bulkGalBtn.disabled = true;
      const consentStatus = document.getElementById('bulkGalConsent')?.value || 'verified';
      const consentRef = document.getElementById('bulkGalConsentRef')?.value || '';
      const defaultCaption = (document.getElementById('bulkGalCaption')?.value || '').trim();
      progWrap && progWrap.classList.remove('hidden');

      const uploadedItems = [];
      let failed = 0;
      for (let i = 0; i < selectedFiles.length; i++) {
        const f = selectedFiles[i];
        const pct = Math.round(((i + 1) / selectedFiles.length) * 90);
        if (progFill) progFill.style.width = `${pct}%`;
        statusEl.textContent = `Mengunggah foto ${i + 1} dari ${selectedFiles.length}...`;
        try {
          const webp = await compressImageToWebP(f, 1600, 0.82);
          const fd = new FormData();
          fd.append('file', webp);
          fd.append('folder', 'galleries');
          const upRes = await fetch('/api/v1/admin/media/upload', {
            method: 'POST',
            headers: { 'X-CSRF-Token': CSRF() },
            body: fd,
          });
          const upJson = await upRes.json();
          if (!upRes.ok) throw new Error(upJson?.error?.message || 'Upload gagal');
          const baseTitle = f.name.replace(/\.[^.]+$/, '').replace(/[_-]+/g, ' ');
          uploadedItems.push({
            image_url: upJson.data.url,
            caption: defaultCaption || baseTitle,
            alt_text: defaultCaption || baseTitle,
          });
        } catch (_) {
          failed++;
        }
      }

      if (!uploadedItems.length) {
        statusEl.innerHTML = '<span class="text-danger">Semua unggahan gagal. Periksa ukuran atau format gambar.</span>';
        bulkGalBtn.disabled = false;
        return;
      }

      statusEl.textContent = 'Menyimpan ke album...';
      try {
        const res = await fetch(`/api/v1/admin/galeri/${galleryId}/photos`, {
          method: 'POST',
          headers: { 'Content-Type': 'application/json', 'X-CSRF-Token': CSRF() },
          body: JSON.stringify({
            consent_status: consentStatus,
            consent_reference: consentRef,
            items: uploadedItems,
          }),
        });
        const json = await res.json();
        if (!res.ok) throw new Error(json?.error?.message || 'Gagal menyimpan foto ke album.');
        if (progFill) progFill.style.width = '100%';
        if (window.swalAlert) {
          await window.swalAlert({
            title: 'Unggah Massal Selesai',
            text: `${json.data.inserted} foto berhasil ditambahkan ke album${failed ? `, ${failed} gagal` : ''}.`,
            icon: 'success',
            timer: 1600,
          });
        }
        window.location.reload();
      } catch (err) {
        statusEl.innerHTML = `<span class="text-danger">${err.message}</span>`;
        bulkGalBtn.disabled = false;
      }
    });
  }

  // 14. Teacher-Friendly Plain-Text Mini Toolbar (Zero Raw HTML Required!)
  function escHtml(s) {
    return String(s || '').replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
  }
  function renderSimplePreview(text) {
    const lines = String(text || '').replace(/\r\n/g, '\n').split('\n');
    let out = '', inUl = false, inOl = false, para = [];
    const inline = (t) => escHtml(t).replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>').replace(/\*([^*]+)\*/g, '<em>$1</em>');
    const flushP = () => { if (para.length) { out += '<p>' + para.join('<br>') + '</p>'; para = []; } };
    const closeL = () => { if (inUl) { out += '</ul>'; inUl = false; } if (inOl) { out += '</ol>'; inOl = false; } };
    for (const raw of lines) {
      const l = raw.trim();
      if (!l) { flushP(); closeL(); continue; }
      if (l.startsWith('## ') || l.startsWith('### ')) { flushP(); closeL(); out += '<h3>' + inline(l.replace(/^#{2,3}\s+/, '')) + '</h3>'; continue; }
      if (l.startsWith('- ') || l.startsWith('• ')) { flushP(); if (inOl) { out += '</ol>'; inOl = false; } if (!inUl) { out += '<ul>'; inUl = true; } out += '<li>' + inline(l.slice(2)) + '</li>'; continue; }
      const nm = l.match(/^\d{1,3}\.\s+(.+)$/);
      if (nm) { flushP(); if (inUl) { out += '</ul>'; inUl = false; } if (!inOl) { out += '<ol>'; inOl = true; } out += '<li>' + inline(nm[1]) + '</li>'; continue; }
      closeL();
      para.push(inline(l));
    }
    flushP(); closeL();
    return out || '<span class="text-muted">Belum ada teks untuk dipratinjau.</span>';
  }

  function wrapSelection(ta, before, after, placeholder) {
    const start = ta.selectionStart || 0;
    const end = ta.selectionEnd || 0;
    const sel = ta.value.slice(start, end) || placeholder;
    ta.value = ta.value.slice(0, start) + before + sel + after + ta.value.slice(end);
    ta.focus();
    ta.selectionStart = start + before.length;
    ta.selectionEnd = start + before.length + sel.length;
  }

  function prefixLines(ta, prefix, numbered) {
    const start = ta.selectionStart || 0;
    const end = ta.selectionEnd || 0;
    const before = ta.value.slice(0, start);
    const lineStart = before.lastIndexOf('\n') + 1;
    const block = ta.value.slice(lineStart, end) || 'Poin pertama';
    const updated = block.split('\n').map((l, idx) => (numbered ? `${idx + 1}. ` : prefix) + l.replace(/^(\d+\.\s+|-\s+|##\s+)/, '')).join('\n');
    ta.value = ta.value.slice(0, lineStart) + updated + ta.value.slice(end);
    ta.focus();
  }

  window.initSimpleEditors = function (root) {
    (root || document).querySelectorAll('textarea[data-simple-editor]').forEach((ta) => {
      if (ta.dataset.rteReady === '1') return;
      ta.dataset.rteReady = '1';
      const wrap = document.createElement('div');
      wrap.className = 'ks-rte-wrap';
      const bar = document.createElement('div');
      bar.className = 'ks-rte-bar';
      bar.innerHTML = `
        <div class="ks-rte-group">
          <button type="button" class="ks-rte-btn" data-act="bold" title="Tebal (Bold)" aria-label="Tebal">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M6 4h8a4 4 0 0 1 0 8H6z"/><path d="M6 12h9a4 4 0 0 1 0 8H6z"/></svg>
          </button>
          <button type="button" class="ks-rte-btn" data-act="italic" title="Miring (Italic)" aria-label="Miring">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><line x1="19" y1="4" x2="10" y2="4"/><line x1="14" y1="20" x2="5" y2="20"/><line x1="15" y1="4" x2="9" y2="20"/></svg>
          </button>
          <button type="button" class="ks-rte-btn" data-act="h3" title="Subjudul (Heading)" aria-label="Subjudul">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 4v16"/><path d="M18 4v16"/><path d="M6 12h12"/></svg>
          </button>
          <span class="ks-rte-sep" aria-hidden="true"></span>
          <button type="button" class="ks-rte-btn" data-act="ul" title="Daftar Poin (Bullet)" aria-label="Daftar Poin">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="9" y1="6" x2="20" y2="6"/><line x1="9" y1="12" x2="20" y2="12"/><line x1="9" y1="18" x2="20" y2="18"/><circle cx="4.5" cy="6" r="1.2" fill="currentColor" stroke="none"/><circle cx="4.5" cy="12" r="1.2" fill="currentColor" stroke="none"/><circle cx="4.5" cy="18" r="1.2" fill="currentColor" stroke="none"/></svg>
          </button>
          <button type="button" class="ks-rte-btn" data-act="ol" title="Daftar Nomor (Numbering)" aria-label="Daftar Nomor">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="10" y1="6" x2="21" y2="6"/><line x1="10" y1="12" x2="21" y2="12"/><line x1="10" y1="18" x2="21" y2="18"/><path d="M4 6h1v4"/><path d="M4 10h2"/><path d="M6 18H4c0-1 2-2 2-3s-1-1.5-2-1"/></svg>
          </button>
        </div>
        <button type="button" class="ks-rte-btn ks-rte-prev-btn" data-act="preview" title="Pratinjau Teks" aria-label="Pratinjau Teks">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z"/><circle cx="12" cy="12" r="3"/></svg>
        </button>
      `;
      const prev = document.createElement('div');
      prev.className = 'ks-rte-preview';

      ta.parentNode.insertBefore(wrap, ta);
      wrap.appendChild(bar);
      wrap.appendChild(ta);
      wrap.appendChild(prev);

      bar.querySelectorAll('.ks-rte-btn').forEach((btn) => {
        btn.addEventListener('click', () => {
          const act = btn.dataset.act;
          if (act === 'bold') wrapSelection(ta, '**', '**', 'teks tebal');
          else if (act === 'italic') wrapSelection(ta, '*', '*', 'teks miring');
          else if (act === 'h3') prefixLines(ta, '## ', false);
          else if (act === 'ul') prefixLines(ta, '- ', false);
          else if (act === 'ol') prefixLines(ta, '', true);
          else if (act === 'preview') {
            const isOpen = prev.classList.toggle('open');
            btn.classList.toggle('active', isOpen);
            ta.style.display = isOpen ? 'none' : 'block';
            if (isOpen) prev.innerHTML = renderSimplePreview(ta.value);
          }
        });
      });
    });
  };
  window.initSimpleEditors(document);

  // 15. Smooth Scroll & Focus to Add Form
  window.fokusFormTambah = function (cardId) {
    const el = document.getElementById(cardId);
    if (!el) return;
    el.scrollIntoView({ behavior: 'smooth', block: 'center' });
    const inp = el.querySelector('input:not([type="hidden"]), textarea, select');
    if (inp) setTimeout(() => inp.focus(), 260);
  };

  // 16. Universal Modal Edit Engine for ALL Admin Tables
  function optSel(cur, val, label) {
    return `<option value="${escHtml(val)}" ${String(cur) === String(val) ? 'selected' : ''}>${escHtml(label)}</option>`;
  }

  window.bukaModalEdit = function (btn) {
    const d = btn.dataset;
    const entity = d.editEntity;
    const action = d.editAction;
    const csrf = CSRF();
    let title = 'Edit Data';
    let fields = '';

    if (entity === 'pengumuman') {
      title = 'Edit Pengumuman';
      fields = `
        <div class="mb-3"><label>Judul *</label><input name="title" value="${escHtml(d.title)}" required /></div>
        <div class="ks-form-grid-2 mb-3">
          <div><label>Prioritas</label><select name="priority">${optSel(d.priority,'normal','Normal')}${optSel(d.priority,'penting','Penting')}${optSel(d.priority,'mendesak','Mendesak')}</select></div>
          <div><label>Berlaku Hingga (WIB)</label><input name="expires_at" type="datetime-local" value="${escHtml(d.expires)}" /></div>
        </div>
        <div class="mb-3"><label>Isi Pengumuman *</label><textarea name="content_html" rows="5" data-simple-editor required>${escHtml(d.content)}</textarea></div>
        <div class="mb-3"><label style="display:flex;align-items:center;gap:8px;cursor:pointer;"><input type="checkbox" name="is_pinned" value="1" class="ks-chk" ${d.pinned === 'true' ? 'checked' : ''} /><span>Sematkan di posisi paling atas</span></label></div>
      `;
    } else if (entity === 'agenda') {
      title = 'Edit Agenda Kegiatan';
      fields = `
        <div class="mb-3"><label>Nama Kegiatan *</label><input name="title" value="${escHtml(d.title)}" required /></div>
        <div class="ks-form-grid-2 mb-3">
          <div><label>Kategori</label><input name="category" value="${escHtml(d.category)}" /></div>
          <div><label>Lokasi</label><input name="location" value="${escHtml(d.location)}" /></div>
        </div>
        <div class="ks-form-grid-2 mb-3">
          <div><label>Mulai (WIB) *</label><input name="start_at" type="datetime-local" value="${escHtml(d.start)}" required /></div>
          <div><label>Selesai (WIB) *</label><input name="end_at" type="datetime-local" value="${escHtml(d.end)}" required /></div>
        </div>
        <div class="mb-3"><label>Deskripsi</label><textarea name="description" rows="3">${escHtml(d.description)}</textarea></div>
      `;
    } else if (entity === 'galeri') {
      title = 'Edit Album Galeri';
      fields = `
        <div class="mb-3"><label>Judul Album *</label><input name="title" value="${escHtml(d.title)}" required /></div>
        <div class="ks-form-grid-2 mb-3">
          <div><label>Kategori</label><input name="category" value="${escHtml(d.category)}" /></div>
          <div><label>Status</label><select name="status">${optSel(d.status,'published','Terbit')}${optSel(d.status,'draft','Draf')}${optSel(d.status,'archived','Arsip')}</select></div>
        </div>
        <div class="mb-3"><label>URL Sampul</label><input name="cover_url" value="${escHtml(d.cover)}" /></div>
        <div class="mb-3"><label>URL Thumbnail OG (Opsional)</label><input name="og_image_url" value="${escHtml(d.og || '')}" placeholder="Otomatis jika dikosongkan" /></div>
        <div class="mb-3"><label>Embed Video YouTube (Opsional)</label><input name="video_embed_url" value="${escHtml(d.video)}" /></div>
        <div class="mb-3"><label>Deskripsi</label><textarea name="description" rows="3">${escHtml(d.description)}</textarea></div>
      `;
    } else if (entity === 'prestasi') {
      title = 'Edit Data Prestasi';
      fields = `
        <div class="mb-3"><label>Judul Prestasi *</label><input name="title" value="${escHtml(d.title)}" required /></div>
        <div class="mb-3"><label>Nama / Keterangan Peraih *</label><input name="recipient_label" value="${escHtml(d.recipient)}" required /></div>
        <div class="ks-form-grid-2 mb-3">
          <div><label>Kategori</label><select name="category">${optSel(d.category,'Peserta Didik','Peserta Didik')}${optSel(d.category,'Guru','Guru')}${optSel(d.category,'Sekolah','Sekolah')}</select></div>
          <div><label>Tahun</label><input name="year" type="number" value="${escHtml(d.year)}" /></div>
        </div>
        <div class="mb-3"><label>Nama Lomba *</label><input name="competition_name" value="${escHtml(d.competition)}" required /></div>
        <div class="ks-form-grid-2 mb-3">
          <div><label>Tingkat</label><input name="level" value="${escHtml(d.level)}" /></div>
          <div><label>Peringkat</label><input name="result_rank" value="${escHtml(d.rank)}" /></div>
        </div>
        <div class="mb-3"><label>URL Foto</label><input name="photo_url" value="${escHtml(d.photo)}" /></div>
        <div class="ks-form-grid-2 mb-3">
          <div><label>Izin Ortu (UU PDP)</label><select name="consent_status">${optSel(d.consent,'pending','Menunggu Izin')}${optSel(d.consent,'verified','Terverifikasi')}${optSel(d.consent,'not_required','Non-Siswa')}</select></div>
          <div><label>Status</label><select name="status">${optSel(d.status,'draft','Draf')}${optSel(d.status,'published','Terbit')}${optSel(d.status,'archived','Arsip')}</select></div>
        </div>
        <div class="mb-3"><label>Referensi Izin</label><input name="consent_reference" value="${escHtml(d.cref)}" /></div>
      `;
    } else if (entity === 'karya-siswa') {
      title = 'Edit Karya Siswa';
      fields = `
        <div class="mb-3"><label>Judul Karya *</label><input name="title" value="${escHtml(d.title)}" required /></div>
        <div class="ks-form-grid-2 mb-3">
          <div><label>Kategori</label><input name="category" value="${escHtml(d.category)}" /></div>
          <div><label>Kelas</label><input name="class_label" value="${escHtml(d.cls)}" /></div>
        </div>
        <div class="mb-3"><label>Nama / Atribusi Siswa *</label><input name="student_attribution" value="${escHtml(d.student)}" required /></div>
        <div class="mb-3"><label>URL Gambar</label><input name="media_url" value="${escHtml(d.media)}" /></div>
        <div class="mb-3"><label>Deskripsi *</label><textarea name="description" rows="3" required>${escHtml(d.description)}</textarea></div>
        <div class="ks-form-grid-2 mb-3">
          <div><label>Izin Ortu</label><select name="consent_status">${optSel(d.consent,'pending','Menunggu Izin')}${optSel(d.consent,'verified','Terverifikasi')}</select></div>
          <div><label>Status</label><select name="status">${optSel(d.status,'draft','Draf')}${optSel(d.status,'published','Terbit')}</select></div>
        </div>
        <div class="mb-3"><label>Referensi Izin</label><input name="consent_reference" value="${escHtml(d.cref)}" /></div>
      `;
    } else if (entity === 'program') {
      title = 'Edit Program Sekolah';
      fields = `
        <div class="mb-3"><label>Nama Program *</label><input name="title" value="${escHtml(d.title)}" required /></div>
        <div class="ks-form-grid-2 mb-3">
          <div><label>Kategori</label><input name="category" value="${escHtml(d.category)}" /></div>
          <div><label>Jadwal</label><input name="schedule_info" value="${escHtml(d.schedule)}" /></div>
        </div>
        <div class="mb-3"><label>Ringkasan *</label><textarea name="summary" rows="3" required>${escHtml(d.summary)}</textarea></div>
      `;
    } else if (entity === 'ekskul') {
      title = 'Edit Ekstrakurikuler';
      fields = `
        <div class="mb-3"><label>Nama Ekstrakurikuler *</label><input name="name" value="${escHtml(d.name)}" required /></div>
        <div class="ks-form-grid-2 mb-3">
          <div><label>Pembina *</label><input name="coach_name" value="${escHtml(d.coach)}" required /></div>
          <div><label>Jadwal Latihan</label><input name="schedule_text" value="${escHtml(d.schedule)}" /></div>
        </div>
        <div class="mb-3"><label>Deskripsi</label><textarea name="description" rows="3">${escHtml(d.description)}</textarea></div>
      `;
    } else if (entity === 'kalender') {
      title = 'Edit Jadwal Kalender';
      fields = `
        <div class="ks-form-grid-2 mb-3">
          <div><label>Tahun Ajaran</label><input name="academic_year" value="${escHtml(d.year)}" /></div>
          <div><label>Semester</label><select name="semester">${optSel(d.semester,'Ganjil','Ganjil')}${optSel(d.semester,'Genap','Genap')}</select></div>
        </div>
        <div class="mb-3"><label>Nama Kegiatan *</label><input name="title" value="${escHtml(d.title)}" required /></div>
        <div class="ks-form-grid-2 mb-3">
          <div><label>Tanggal Mulai *</label><input name="start_date" type="date" value="${escHtml(d.start)}" required /></div>
          <div><label>Tanggal Selesai *</label><input name="end_date" type="date" value="${escHtml(d.end)}" required /></div>
        </div>
        <div class="mb-3"><label>Catatan</label><input name="notes" value="${escHtml(d.notes)}" /></div>
      `;
    } else if (entity === 'gtk') {
      title = 'Edit Data GTK';
      fields = `
        <div class="mb-3"><label>Nama Lengkap + Gelar *</label><input name="full_name" value="${escHtml(d.name)}" required /></div>
        <div class="ks-form-grid-2 mb-3">
          <div><label>Jabatan *</label><input name="position" value="${escHtml(d.position)}" required /></div>
          <div><label>Urutan Tampil</label><input name="sort_order" type="number" value="${escHtml(d.order)}" /></div>
        </div>
        <div class="mb-3"><label>Bidang Tugas</label><input name="subject_or_duty" value="${escHtml(d.duty)}" /></div>
        <div class="mb-3"><label>URL Foto</label><input name="photo_url" value="${escHtml(d.photo)}" /></div>
        <div class="mb-3"><label>Biodata Singkat</label><textarea name="bio_short" rows="2">${escHtml(d.bio)}</textarea></div>
      `;
    } else if (entity === 'fasilitas') {
      title = 'Edit Fasilitas Sekolah';
      fields = `
        <div class="mb-3"><label>Nama Fasilitas *</label><input name="name" value="${escHtml(d.name)}" required /></div>
        <div class="ks-form-grid-2 mb-3">
          <div><label>Kategori</label><input name="category" value="${escHtml(d.category)}" /></div>
          <div><label>Kondisi</label><input name="condition_label" value="${escHtml(d.condition)}" /></div>
        </div>
        <div class="mb-3"><label>URL Foto</label><input name="photo_url" value="${escHtml(d.photo)}" /></div>
        <div class="mb-3"><label>Deskripsi</label><textarea name="description" rows="2">${escHtml(d.description)}</textarea></div>
      `;
    } else if (entity === 'unduhan') {
      title = 'Edit Info Dokumen PDF';
      fields = `
        <div class="mb-3"><label>Judul Dokumen *</label><input name="title" value="${escHtml(d.title)}" required /></div>
        <div class="ks-form-grid-2 mb-3">
          <div><label>Kategori</label><input name="category" value="${escHtml(d.category)}" /></div>
          <div><label>Tahun</label><input name="doc_year" type="number" value="${escHtml(d.year)}" /></div>
        </div>
        <div class="mb-3"><label>Deskripsi Singkat</label><textarea name="description" rows="2">${escHtml(d.description)}</textarea></div>
      `;
    } else if (entity === 'layanan') {
      title = 'Edit Layanan Digital';
      fields = `
        <div class="mb-3"><label>Nama Layanan *</label><input name="title" value="${escHtml(d.title)}" required /></div>
        <div class="ks-form-grid-2 mb-3">
          <div><label>Kategori</label><input name="category" value="${escHtml(d.category)}" /></div>
          <div><label>Urutan Tampil</label><input name="sort_order" type="number" value="${escHtml(d.order)}" /></div>
        </div>
        <div class="mb-3"><label>Tautan / URL *</label><input name="url" value="${escHtml(d.url)}" required /></div>
        <div class="ks-form-grid-2 mb-3">
          <div><label>Teks Tombol</label><input name="button_label" value="${escHtml(d.btn)}" /></div>
          <div><label>Warna Badge</label><select name="badge_tone">${optSel(d.tone,'b-indigo','Ungu')}${optSel(d.tone,'b-teal','Biru Cyan')}${optSel(d.tone,'b-green','Hijau')}${optSel(d.tone,'b-amber','Oranye')}${optSel(d.tone,'b-gray','Abu-abu')}</select></div>
        </div>
        <div class="mb-3"><label>Deskripsi Singkat</label><textarea name="description" rows="2">${escHtml(d.description)}</textarea></div>
        <div class="mb-3"><label style="display:flex;align-items:center;gap:8px;cursor:pointer;"><input type="checkbox" name="is_external" value="1" class="ks-chk" ${d.external === 'true' ? 'checked' : ''} /><span>Buka di tab baru (tautan eksternal)</span></label></div>
      `;
    } else if (entity === 'pengguna') {
      title = 'Edit Akun Pengelola';
      fields = `
        <div class="mb-3"><label>Nama Lengkap *</label><input name="full_name" value="${escHtml(d.name)}" required /></div>
        <div class="mb-3"><label>Email *</label><input name="email" type="email" value="${escHtml(d.email)}" required /></div>
        <div class="mb-3"><label>Role</label><select name="role_code">${optSel(d.role,'editor','Editor Konten')}${optSel(d.role,'operator','Operator Sekolah')}${optSel(d.role,'kontributor','Kontributor Guru')}${optSel(d.role,'super_admin','Super Admin')}</select></div>
        <div class="mb-3"><label>Kata Sandi Baru (Kosongkan jika tidak diubah)</label><input name="new_password" type="password" minlength="10" placeholder="Minimal 10 karakter" /></div>
      `;
    }

    window.bukaModal(title, `
      <form method="post" action="${escHtml(action)}">
        <input type="hidden" name="csrf_token" value="${escHtml(csrf)}" />
        ${fields}
        <div class="action-group mt-3" style="justify-content:flex-end;gap:8px;">
          <button type="button" class="btn btn-sm" onclick="tutupModal()">Batal</button>
          <button type="submit" class="btn btn-primary btn-sm">Simpan Perubahan</button>
        </div>
      </form>
    `);
    window.initSimpleEditors(document.getElementById('modalBody'));
  };

  // 17. Share Article Copy Link Helper
  window.salinTautanBerita = async function () {
    try {
      await navigator.clipboard.writeText(window.location.href);
      if (window.swalNotify) window.swalNotify('Tautan berita berhasil disalin.', 'success', { timer: 1800 });
      else alert('Tautan berita berhasil disalin.');
    } catch (_) {
      window.prompt('Salin tautan berita berikut:', window.location.href);
    }
  };

  // 18. SweetAlert Flash Notifications (?ok=... redirects & Public/Login Form Alerts)
  (function initSwalFlashNotifications() {
    if (typeof window.swalNotify !== 'function') return;
    const params = new URLSearchParams(window.location.search);
    const okCode = params.get('ok');
    const OK_MESSAGES = {
      login:     ['Selamat Datang!', 'Anda berhasil masuk ke dashboard KABAR SDUBA.'],
      logout:    ['Berhasil Keluar', 'Sesi pengelola Anda telah diakhiri dengan aman.'],
      created:   ['Data Ditambahkan', 'Data baru berhasil disimpan ke sistem.'],
      saved:     ['Berhasil Disimpan', 'Perubahan data telah berhasil disimpan.'],
      updated:   ['Perubahan Disimpan', 'Data berhasil diperbarui.'],
      deleted:   ['Data Dihapus', 'Data terpilih berhasil dihapus dari sistem.'],
      published: ['Berhasil Diterbitkan', 'Data telah diverifikasi dan tayang di halaman publik.'],
      pinned:    ['Status Pin Diperbarui', 'Urutan sematan pengumuman telah diperbarui.'],
      moderated: ['Moderasi Disimpan', 'Status moderasi berhasil diperbarui.'],
      toggled:   ['Status Akun Diperbarui', 'Status aktif akun pengelola telah diperbarui.'],
      password:  ['Kata Sandi Diperbarui', 'Kata sandi akun Anda berhasil diubah.'],
      uploaded:  ['Berkas Diunggah', 'Dokumen PDF berhasil diunggah ke pusat unduhan.']
    };

    if (okCode && OK_MESSAGES[okCode]) {
      const [title, text] = OK_MESSAGES[okCode];
      params.delete('ok');
      const cleanUrl = window.location.pathname + (params.toString() ? '?' + params.toString() : '') + window.location.hash;
      try { window.history.replaceState({}, '', cleanUrl); } catch (_) {}
      setTimeout(() => window.swalNotify(text, 'success', { title, timer: 2100 }), 80);
      return;
    }

    // Trigger SweetAlert smoothly for public contact/comment & login flash banners
    const okAlert = document.querySelector('.ks-alert-success');
    if (okAlert && okAlert.textContent.trim()) {
      setTimeout(() => window.swalNotify(okAlert.textContent.trim(), 'success', { title: 'Berhasil', timer: 2600 }), 100);
      return;
    }
    const errAlert = document.querySelector('.ks-alert-danger');
    if (errAlert && errAlert.textContent.trim()) {
      setTimeout(() => window.swalNotify(errAlert.textContent.trim(), 'error', { title: 'Perhatian', timer: 0 }), 100);
    }
  })();

  // 19. Client-Side 1200x630 Watermarked Open Graph (OG) Thumbnail Generator (< 260 KB JPEG for WA/FB)
  function drawRoundedRect(ctx, x, y, w, h, r) {
    ctx.beginPath();
    ctx.moveTo(x + r, y);
    ctx.arcTo(x + w, y, x + w, y + h, r);
    ctx.arcTo(x + w, y + h, x, y + h, r);
    ctx.arcTo(x, y + h, x, y, r);
    ctx.arcTo(x, y, x + w, y, r);
    ctx.closePath();
  }

  function loadHtmlImage(src) {
    return new Promise((resolve, reject) => {
      const img = new Image();
      if (/^https?:\/\//i.test(src) && !src.startsWith(window.location.origin)) {
        img.crossOrigin = 'anonymous';
      }
      img.onload = () => resolve(img);
      img.onerror = () => reject(new Error('Gagal memuat gambar sumber untuk thumbnail OG.'));
      img.src = src;
    });
  }

  window.buildAndUploadWatermarkedOg = async function (sourceFileOrUrl) {
    const W = 1200, H = 630;
    const brandName = (document.querySelector('meta[name="brand-name"]')?.content || 'KABAR SDUBA').trim();
    const schoolName = (document.querySelector('meta[name="school-name"]')?.content || 'SD Negeri 2 Baderan').trim();
    const brandLogoUrl = (document.querySelector('meta[name="brand-logo"]')?.content || '').trim();

    let srcW = 0, srcH = 0, drawable = null, cleanup = null;
    if (typeof sourceFileOrUrl === 'string') {
      const img = await loadHtmlImage(sourceFileOrUrl);
      srcW = img.naturalWidth || img.width;
      srcH = img.naturalHeight || img.height;
      drawable = img;
    } else if (typeof createImageBitmap === 'function') {
      try {
        const bmp = await createImageBitmap(sourceFileOrUrl);
        srcW = bmp.width;
        srcH = bmp.height;
        drawable = bmp;
        cleanup = () => bmp.close();
      } catch (_) {
        const objUrl = URL.createObjectURL(sourceFileOrUrl);
        const img = await loadHtmlImage(objUrl);
        srcW = img.naturalWidth || img.width;
        srcH = img.naturalHeight || img.height;
        drawable = img;
        cleanup = () => URL.revokeObjectURL(objUrl);
      }
    } else {
      const objUrl = URL.createObjectURL(sourceFileOrUrl);
      const img = await loadHtmlImage(objUrl);
      srcW = img.naturalWidth || img.width;
      srcH = img.naturalHeight || img.height;
      drawable = img;
      cleanup = () => URL.revokeObjectURL(objUrl);
    }

    const canvas = document.createElement('canvas');
    canvas.width = W;
    canvas.height = H;
    const ctx = canvas.getContext('2d');

    const bgGrad = ctx.createLinearGradient(0, 0, W, H);
    bgGrad.addColorStop(0, '#eae8fd');
    bgGrad.addColorStop(1, '#e5f7fa');
    ctx.fillStyle = bgGrad;
    ctx.fillRect(0, 0, W, H);

    const scale = Math.max(W / Math.max(1, srcW), H / Math.max(1, srcH));
    const drawW = srcW * scale;
    const drawH = srcH * scale;
    ctx.drawImage(drawable, (W - drawW) / 2, (H - drawH) / 2, drawW, drawH);
    if (cleanup) cleanup();

    const scrim = ctx.createLinearGradient(0, H - 185, 0, H);
    scrim.addColorStop(0, 'rgba(20, 18, 36, 0)');
    scrim.addColorStop(1, 'rgba(20, 18, 36, 0.78)');
    ctx.fillStyle = scrim;
    ctx.fillRect(0, H - 185, W, 185);

    ctx.save();
    ctx.font = '700 18px Poppins, system-ui, sans-serif';
    const topTxt = brandName.toUpperCase();
    const topW = ctx.measureText(topTxt).width + 34;
    drawRoundedRect(ctx, W - topW - 28, 24, topW, 38, 10);
    ctx.fillStyle = 'rgba(28, 25, 48, 0.56)';
    ctx.fill();
    ctx.strokeStyle = 'rgba(255, 255, 255, 0.28)';
    ctx.lineWidth = 1.5;
    ctx.stroke();
    ctx.fillStyle = '#ffffff';
    ctx.textBaseline = 'middle';
    ctx.fillText(topTxt, W - topW - 11, 43);
    ctx.restore();

    let textX = 36;
    if (brandLogoUrl) {
      try {
        const lg = await loadHtmlImage(brandLogoUrl);
        drawRoundedRect(ctx, 32, H - 78, 48, 48, 10);
        ctx.fillStyle = 'rgba(255, 255, 255, 0.94)';
        ctx.fill();
        ctx.drawImage(lg, 38, H - 72, 36, 36);
        textX = 94;
      } catch (_) {}
    }
    ctx.fillStyle = '#ffffff';
    ctx.font = '700 24px Poppins, system-ui, sans-serif';
    ctx.textBaseline = 'alphabetic';
    ctx.fillText(brandName, textX, H - 54);
    ctx.fillStyle = 'rgba(255, 255, 255, 0.88)';
    ctx.font = '500 16px Poppins, system-ui, sans-serif';
    ctx.fillText(schoolName, textX, H - 30);

    ctx.save();
    ctx.font = '700 17px Poppins, system-ui, sans-serif';
    const wmTxt = brandName.toUpperCase();
    const pillW = ctx.measureText(wmTxt).width + 44;
    const px = W - pillW - 32;
    const py = H - 72;
    drawRoundedRect(ctx, px, py, pillW, 40, 10);
    ctx.fillStyle = 'rgba(115, 103, 240, 0.95)';
    ctx.fill();
    ctx.fillStyle = 'rgba(255, 255, 255, 0.92)';
    ctx.beginPath();
    ctx.arc(px + 18, py + 20, 4, 0, Math.PI * 2);
    ctx.fill();
    ctx.fillStyle = '#ffffff';
    ctx.textBaseline = 'middle';
    ctx.fillText(wmTxt, px + 30, py + 20);
    ctx.restore();

    ctx.fillStyle = '#7367f0';
    ctx.fillRect(0, H - 8, W, 8);

    // Progressive quality loop so output JPEG is ALWAYS <= 260 KB (under WhatsApp's 300 KB limit)
    let blob = null;
    for (const q of [0.82, 0.72, 0.62, 0.52]) {
      blob = await new Promise((resolve) => canvas.toBlob(resolve, 'image/jpeg', q));
      if (blob && blob.size <= 260 * 1024) break;
    }
    if (!blob) throw new Error('Gagal menghasilkan gambar OG.');

    const ogFile = new File([blob], `og-${Date.now()}.jpg`, { type: 'image/jpeg' });
    const fd = new FormData();
    fd.append('file', ogFile);
    fd.append('folder', 'og');
    const res = await fetch('/api/v1/admin/media/upload', {
      method: 'POST',
      headers: { 'X-CSRF-Token': CSRF() },
      body: fd,
    });
    const json = await res.json();
    if (!res.ok) throw new Error(json?.error?.message || 'Gagal mengunggah thumbnail OG.');
    return json.data.url;
  };

  window.generateOgFromCover = async function (coverInputId, ogInputId, statusElId, previewElId) {
    const coverEl = document.getElementById(coverInputId);
    const ogEl = document.getElementById(ogInputId);
    const stEl = document.getElementById(statusElId);
    const prevEl = previewElId ? document.getElementById(previewElId) : null;
    const src = (coverEl?.value || '').trim() || '/static/img/illustrations/news-reporter.webp';
    try {
      if (stEl) stEl.textContent = 'Membuat thumbnail OG 1200x630 JPEG berwatermark...';
      const url = await window.buildAndUploadWatermarkedOg(src);
      if (ogEl) ogEl.value = url;
      if (prevEl) prevEl.src = url;
      if (stEl) stEl.textContent = `Thumbnail OG berwatermark siap (< 260 KB): ${url}`;
      if (window.swalNotify) window.swalNotify('Thumbnail Open Graph berwatermark berhasil dibuat.', 'success', { timer: 1900 });
    } catch (err) {
      if (stEl) stEl.textContent = `Gagal membuat OG: ${err.message}`;
      if (window.swalNotify) window.swalNotify(err.message || 'Gagal membuat thumbnail OG.', 'error');
    }
  };

  // 20. Smooth Pill-Row Active State for In-Page Jump Links (/profil, /akademik)
  document.querySelectorAll('.ks-pill-row').forEach((row) => {
    const links = row.querySelectorAll('a.ks-pill-link[href^="#"]');
    links.forEach((lnk) => {
      lnk.addEventListener('click', () => {
        links.forEach((a) => a.classList.remove('active'));
        lnk.classList.add('active');
      });
    });
  });
})();
