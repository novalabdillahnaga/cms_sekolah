use std::collections::HashMap;

use axum::{
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
};

/// Parse CSV RFC 4180 dengan deteksi otomatis pemisah koma (,) atau titik koma (;) khas Excel Indonesia
pub fn parse_csv_rows(raw: &str) -> Vec<HashMap<String, String>> {
    let cleaned = raw
        .trim_start_matches('\u{feff}')
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    let first_line = cleaned.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
    let semi_count = first_line.matches(';').count();
    let comma_count = first_line.matches(',').count();
    let delim = if semi_count > comma_count { ';' } else { ',' };

    let mut records: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut chars = cleaned.chars().peekable();

    while let Some(c) = chars.next() {
        if in_quotes {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(c);
            }
        } else if c == '"' {
            in_quotes = true;
        } else if c == delim {
            row.push(field.trim().to_string());
            field.clear();
        } else if c == '\n' {
            row.push(field.trim().to_string());
            field.clear();
            if row.iter().any(|s| !s.is_empty()) {
                records.push(row);
            }
            row = Vec::new();
        } else {
            field.push(c);
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field.trim().to_string());
        if row.iter().any(|s| !s.is_empty()) {
            records.push(row);
        }
    }

    if records.len() < 2 {
        return vec![];
    }

    let headers: Vec<String> = records[0]
        .iter()
        .map(|h| h.trim().to_lowercase().replace(' ', "_").replace('-', "_"))
        .collect();

    let mut out = Vec::with_capacity(records.len() - 1);
    for rec in records.into_iter().skip(1) {
        let mut map = HashMap::new();
        for (i, key) in headers.iter().enumerate() {
            if !key.is_empty() {
                let val = rec.get(i).cloned().unwrap_or_default();
                map.insert(key.clone(), val);
            }
        }
        out.push(map);
    }
    out
}

pub fn get_field<'a>(row: &'a HashMap<String, String>, keys: &[&str]) -> &'a str {
    for k in keys {
        if let Some(v) = row.get(*k) {
            let trimmed = v.trim();
            if !trimmed.is_empty() {
                return trimmed;
            }
        }
    }
    ""
}

fn csv_escape(val: &str) -> String {
    if val.contains(',') || val.contains('"') || val.contains('\n') || val.contains('\r') {
        format!("\"{}\"", val.replace('"', "\"\""))
    } else {
        val.to_string()
    }
}

/// Menghasilkan berkas CSV UTF-8 BOM agar langsung terbuka rapi di Microsoft Excel
pub fn csv_download_response(filename: &str, headers: &[&str], rows: &[Vec<String>]) -> Response {
    let mut out = String::from("\u{feff}");
    out.push_str(
        &headers
            .iter()
            .map(|h| csv_escape(h))
            .collect::<Vec<_>>()
            .join(","),
    );
    out.push('\n');
    for r in rows {
        out.push_str(
            &r.iter()
                .map(|c| csv_escape(c))
                .collect::<Vec<_>>()
                .join(","),
        );
        out.push('\n');
    }

    let mut hdrs = HeaderMap::new();
    hdrs.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/csv; charset=utf-8"),
    );
    hdrs.insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_str(&format!(r#"attachment; filename="{filename}""#))
            .unwrap_or_else(|_| HeaderValue::from_static("attachment")),
    );
    (StatusCode::OK, hdrs, out).into_response()
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// Menghasilkan berkas Excel SpreadsheetML (.xls) berkop KABAR SDUBA / SDN 2 Baderan
pub fn excel_download_response(
    filename: &str,
    org_header: &str,
    sheet_title: &str,
    headers: &[&str],
    rows: &[Vec<String>],
) -> Response {
    let col_count = headers.len().max(1);
    let mut xml = String::with_capacity(4096 + rows.len() * 256);
    xml.push_str(
        r##"<?xml version="1.0" encoding="UTF-8"?>
<?mso-application progid="Excel.Sheet"?>
<Workbook xmlns="urn:schemas-microsoft-com:office:spreadsheet"
 xmlns:ss="urn:schemas-microsoft-com:office:spreadsheet">
 <Styles>
  <Style ss:ID="Title">
   <Font ss:FontName="Poppins" ss:Size="12" ss:Bold="1" ss:Color="#444050"/>
   <Alignment ss:Horizontal="Left" ss:Vertical="Center"/>
  </Style>
  <Style ss:ID="Header">
   <Font ss:FontName="Poppins" ss:Size="10" ss:Bold="1" ss:Color="#FFFFFF"/>
   <Interior ss:Color="#7367F0" ss:Pattern="Solid"/>
   <Alignment ss:Horizontal="Center" ss:Vertical="Center" ss:WrapText="1"/>
   <Borders>
    <Border ss:Position="Bottom" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#5E52D6"/>
    <Border ss:Position="Top" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#5E52D6"/>
    <Border ss:Position="Left" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#5E52D6"/>
    <Border ss:Position="Right" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#5E52D6"/>
   </Borders>
  </Style>
  <Style ss:ID="Cell">
   <Font ss:FontName="Poppins" ss:Size="10" ss:Color="#444050"/>
   <Alignment ss:Vertical="Center" ss:WrapText="1"/>
   <Borders>
    <Border ss:Position="Bottom" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#E6E6EB"/>
    <Border ss:Position="Left" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#E6E6EB"/>
    <Border ss:Position="Right" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#E6E6EB"/>
   </Borders>
  </Style>
 </Styles>
 <Worksheet ss:Name="Data">
  <Table>
"##,
    );

    for _ in 0..col_count {
        xml.push_str("   <Column ss:AutoFitWidth=\"1\" ss:Width=\"145\"/>\n");
    }

    xml.push_str(&format!(
        "   <Row ss:Height=\"26\"><Cell ss:MergeAcross=\"{}\" ss:StyleID=\"Title\"><Data ss:Type=\"String\">{} | {}</Data></Cell></Row>\n",
        col_count.saturating_sub(1),
        xml_escape(org_header),
        xml_escape(sheet_title)
    ));
    xml.push_str("   <Row ss:Height=\"8\"/>\n");

    xml.push_str("   <Row ss:Height=\"24\">");
    for h in headers {
        xml.push_str(&format!(
            "<Cell ss:StyleID=\"Header\"><Data ss:Type=\"String\">{}</Data></Cell>",
            xml_escape(h)
        ));
    }
    xml.push_str("</Row>\n");

    for r in rows {
        xml.push_str("   <Row>");
        for c in r {
            xml.push_str(&format!(
                "<Cell ss:StyleID=\"Cell\"><Data ss:Type=\"String\">{}</Data></Cell>",
                xml_escape(c)
            ));
        }
        xml.push_str("</Row>\n");
    }

    xml.push_str("  </Table>\n </Worksheet>\n</Workbook>");

    let mut hdrs = HeaderMap::new();
    hdrs.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/vnd.ms-excel; charset=utf-8"),
    );
    hdrs.insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_str(&format!(r#"attachment; filename="{filename}""#))
            .unwrap_or_else(|_| HeaderValue::from_static("attachment")),
    );
    (StatusCode::OK, hdrs, xml).into_response()
}
