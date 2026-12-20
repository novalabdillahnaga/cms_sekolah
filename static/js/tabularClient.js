// ============================================================================
// KABAR SDUBA — CLIENT-SIDE EXCEL (.xlsx) & CSV PARSER (ZERO EXTERNAL CDN)
// ============================================================================
(function () {
  function decodeXmlEntities(s) {
    return String(s || '')
      .replace(/&amp;/g, '&').replace(/&lt;/g, '<').replace(/&gt;/g, '>')
      .replace(/&quot;/g, '"').replace(/&apos;/g, "'")
      .replace(/&#(\d+);/g, (_, n) => String.fromCharCode(Number(n)))
      .replace(/&#x([0-9a-fA-F]+);/g, (_, h) => String.fromCharCode(parseInt(h, 16)));
  }

  function colLettersToIndex(letters) {
    let idx = 0;
    for (let i = 0; i < letters.length; i++) idx = idx * 26 + (letters.charCodeAt(i) - 64);
    return idx - 1;
  }

  async function inflateRawBytes(uint8) {
    if (typeof DecompressionStream === 'undefined') {
      throw new Error('Browser tidak mendukung ekstraksi .xlsx langsung. Simpan berkas sebagai CSV dari Excel.');
    }
    const ds = new DecompressionStream('deflate-raw');
    const writer = ds.writable.getWriter();
    writer.write(uint8);
    writer.close();
    const out = await new Response(ds.readable).arrayBuffer();
    return new Uint8Array(out);
  }

  async function extractZipTextEntries(arrayBuffer) {
    const view = new DataView(arrayBuffer);
    const bytes = new Uint8Array(arrayBuffer);
    let eocd = -1;
    const minPos = Math.max(0, bytes.length - 65557);
    for (let i = bytes.length - 22; i >= minPos; i--) {
      if (view.getUint32(i, true) === 0x06054b50) { eocd = i; break; }
    }
    if (eocd === -1) throw new Error('Berkas .xlsx tidak valid.');

    const totalEntries = view.getUint16(eocd + 10, true);
    let pos = view.getUint32(eocd + 16, true);
    const decoder = new TextDecoder('utf-8');
    const entries = {};

    for (let i = 0; i < totalEntries; i++) {
      if (pos + 46 > bytes.length || view.getUint32(pos, true) !== 0x02014b50) break;
      const method = view.getUint16(pos + 10, true);
      const compSize = view.getUint32(pos + 20, true);
      const nameLen = view.getUint16(pos + 28, true);
      const extraLen = view.getUint16(pos + 30, true);
      const commentLen = view.getUint16(pos + 32, true);
      const localOffset = view.getUint32(pos + 42, true);
      const name = decoder.decode(bytes.subarray(pos + 46, pos + 46 + nameLen));

      if (name === 'xl/sharedStrings.xml' || /^xl\/worksheets\/sheet1\.xml$/i.test(name)) {
        const lhNameLen = view.getUint16(localOffset + 26, true);
        const lhExtraLen = view.getUint16(localOffset + 28, true);
        const dataStart = localOffset + 30 + lhNameLen + lhExtraLen;
        const slice = bytes.subarray(dataStart, dataStart + compSize);
        let rawBytes;
        if (method === 0) rawBytes = slice;
        else if (method === 8) rawBytes = await inflateRawBytes(slice);
        else throw new Error('Metode kompresi XLSX tidak didukung.');
        entries[name] = decoder.decode(rawBytes);
      }
      pos += 46 + nameLen + extraLen + commentLen;
    }
    return entries;
  }

  function parseXlsxXmlToCsv(entries) {
    const ssXml = entries['xl/sharedStrings.xml'] || '';
    const sharedStrings = [];
    const siRe = /<si\b[^>]*>([\s\S]*?)<\/si>/gi;
    let m;
    while ((m = siRe.exec(ssXml)) !== null) {
      const tParts = [];
      const tRe = /<t\b[^>]*>([\s\S]*?)<\/t>/gi;
      let tm;
      while ((tm = tRe.exec(m[1])) !== null) tParts.push(decodeXmlEntities(tm[1]));
      sharedStrings.push(tParts.join(''));
    }

    const sheetKey = Object.keys(entries).find((k) => /^xl\/worksheets\/sheet1\.xml$/i.test(k));
    if (!sheetKey) throw new Error('Sheet1 tidak ditemukan pada file Excel.');
    const sheetXml = entries[sheetKey];

    const rows = [];
    const rowRe = /<row\b[^>]*>([\s\S]*?)<\/row>/gi;
    while ((m = rowRe.exec(sheetXml)) !== null) {
      const cells = [];
      const cellRe = /<c\b([^>]*)>([\s\S]*?)<\/c>/gi;
      let cm;
      while ((cm = cellRe.exec(m[1])) !== null) {
        const attrs = cm[1];
        const inner = cm[2];
        const refM = /r="([A-Z]+)\d+"/i.exec(attrs);
        const colIdx = refM ? colLettersToIndex(refM[1].toUpperCase()) : cells.length;
        const typeM = /t="([^"]+)"/i.exec(attrs);
        const cellType = typeM ? typeM[1] : '';
        let val = '';
        if (cellType === 'inlineStr') {
          const tParts = [];
          const tRe = /<t\b[^>]*>([\s\S]*?)<\/t>/gi;
          let tm;
          while ((tm = tRe.exec(inner)) !== null) tParts.push(decodeXmlEntities(tm[1]));
          val = tParts.join('');
        } else {
          const vM = /<v[^>]*>([\s\S]*?)<\/v>/i.exec(inner);
          if (vM) val = cellType === 's' ? (sharedStrings[parseInt(vM[1], 10)] || '') : decodeXmlEntities(vM[1]);
        }
        while (cells.length <= colIdx) cells.push('');
        cells[colIdx] = val;
      }
      if (cells.some((c) => String(c).trim() !== '')) rows.push(cells);
    }
    if (!rows.length) throw new Error('Lembar kerja Excel kosong.');
    const csvEscape = (v) => {
      const s = String(v ?? '');
      return /[",\r\n]/.test(s) ? `"${s.replace(/"/g, '""')}"` : s;
    };
    return rows.map((r) => r.map(csvEscape).join(',')).join('\n');
  }

  window.readTabularFileAsCsv = async function (file) {
    const name = (file.name || '').toLowerCase();
    if (name.endsWith('.xlsx')) {
      const buf = await file.arrayBuffer();
      const entries = await extractZipTextEntries(buf);
      return parseXlsxXmlToCsv(entries);
    }
    return await file.text();
  };
})();
