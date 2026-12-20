(() => {
  const toggle = document.getElementById('mobileMenuToggle');
  const menu = document.getElementById('publicNavMenu');
  if (toggle && menu) {
    toggle.addEventListener('click', () => {
      const open = menu.classList.toggle('open');
      toggle.setAttribute('aria-expanded', open ? 'true' : 'false');
    });
  }

  // Lightbox sederhana untuk Galeri
  document.querySelectorAll('[data-lightbox]').forEach((img) => {
    img.style.cursor = 'zoom-in';
    img.addEventListener('click', () => {
      const overlay = document.createElement('div');
      overlay.style.cssText = 'position:fixed;inset:0;z-index:999;background:rgba(20,18,30,0.88);display:grid;place-items:center;padding:1.25rem;cursor:zoom-out;';
      const figure = document.createElement('figure');
      figure.style.cssText = 'margin:0;max-width:960px;text-align:center;';
      const fullImg = document.createElement('img');
      fullImg.src = img.dataset.lightbox || img.src;
      fullImg.alt = img.alt || '';
      fullImg.style.cssText = 'max-height:82vh;border-radius:10px;box-shadow:0 20px 50px rgba(0,0,0,0.45);margin:0 auto;';
      figure.appendChild(fullImg);
      if (img.dataset.caption) {
        const cap = document.createElement('figcaption');
        cap.textContent = img.dataset.caption;
        cap.style.cssText = 'color:#eef;margin-top:0.75rem;font-size:0.9rem;';
        figure.appendChild(cap);
      }
      overlay.appendChild(figure);
      overlay.addEventListener('click', () => overlay.remove());
      document.body.appendChild(overlay);
    });
  });
})();
