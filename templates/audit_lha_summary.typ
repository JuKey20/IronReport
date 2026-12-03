#import "components/header.typ": report_header
#import "components/footer.typ": report_footer
#import "components/tables.typ": confidential_watermark, format_idr, severity_badge, styled_table

#let payload = json("/data.json")
#let meta = payload.at("document_metadata", default: (:))
#let layout = payload.at("layout_options", default: (:))
#let margin_cfg = layout.at("margin", default: (:))
#let data = payload.at("data", default: payload)

#let doc_title = meta.at("title", default: "Laporan Hasil Audit")
#let doc_author = meta.at("author", default: "IronReport Engine")
#let is_confidential = meta.at("confidential", default: false)
#let paper_size = layout.at("paper_size", default: "a4")
#let is_landscape = layout.at("orientation", default: "portrait") == "landscape"

#let parse_len(raw, fallback) = {
  if type(raw) != str { return fallback }
  if raw.ends-with("cm") {
    float(raw.trim("cm")) * 1cm
  } else if raw.ends-with("mm") {
    float(raw.trim("mm")) * 1mm
  } else if raw.ends-with("pt") {
    float(raw.trim("pt")) * 1pt
  } else if raw.ends-with("in") {
    float(raw.trim("in")) * 1in
  } else {
    fallback
  }
}

#set document(title: doc_title, author: doc_author)
#set text(size: 9.5pt, fill: rgb("#1e293b"))
#set page(
  paper: paper_size,
  flipped: is_landscape,
  margin: (
    top: parse_len(margin_cfg.at("top", default: "2.5cm"), 2.5cm),
    bottom: parse_len(margin_cfg.at("bottom", default: "2.5cm"), 2.5cm),
    left: parse_len(margin_cfg.at("left", default: "3cm"), 3cm),
    right: parse_len(margin_cfg.at("right", default: "2.5cm"), 2.5cm),
  ),
  header: report_header(
    title: doc_title,
    subtitle: data.at("nomor_lha", default: none),
    logo_path: data.at("logo_path", default: "/branding/logo_placeholder.svg"),
    badge: if is_confidential { "CONFIDENTIAL" } else { none },
  ),
  footer: report_footer(
    author: doc_author,
    document_no: data.at("nomor_lha", default: none),
  ),
  background: confidential_watermark(enabled: is_confidential),
)

#let tim = data.at("tim_audit", default: (:))
#let anggota = tim.at("anggota", default: ())
#let temuan = data.at("daftar_temuan", default: ())

#block(
  width: 100%,
  fill: rgb("#f8fafc"),
  stroke: 0.75pt + rgb("#cbd5e1"),
  radius: 4pt,
  inset: 12pt,
)[
  #text(size: 13pt, weight: "bold", fill: rgb("#0f172a"))[#doc_title]
  #v(6pt)
  #grid(
    columns: (110pt, 1fr, 100pt, 1fr),
    row-gutter: 5pt,
    column-gutter: 8pt,
    text(weight: "semibold", fill: rgb("#475569"))[Nomor LHA],
    [#data.at("nomor_lha", default: "-")],
    text(weight: "semibold", fill: rgb("#475569"))[Tanggal Terbit],
    [#data.at("tanggal_terbit", default: "-")],
    text(weight: "semibold", fill: rgb("#475569"))[Ketua Tim],
    [#tim.at("katim", default: "-")],
    text(weight: "semibold", fill: rgb("#475569"))[Anggota Tim],
    [#if anggota.len() > 0 { anggota.join(", ") } else { "-" }],
  )
]

#v(12pt)
#text(size: 11pt, weight: "bold", fill: rgb("#0f172a"))[1. Ringkasan Eksekutif]
#v(4pt)
#par(justify: true)[#data.at("ringkasan_eksekutif", default: "-")]

#v(14pt)
#text(size: 11pt, weight: "bold", fill: rgb("#0f172a"))[2. Daftar Temuan Audit]
#v(6pt)

#let total_nominal = temuan.fold(0.0, (acc, item) => acc + float(item.at("nominal", default: 0)))

#let rows = temuan.map(item => (
  text(weight: "semibold")[#item.at("kode", default: "-")],
  [
    #text(weight: "semibold")[#item.at("judul", default: "-")]
    #v(2pt)
    #text(size: 8.5pt, fill: rgb("#475569"))[Rekomendasi: #item.at("rekomendasi", default: "-")]
  ],
  severity_badge(item.at("bobot", default: "RENDAH")),
  align(right)[#format_idr(float(item.at("nominal", default: 0)))],
))

#styled_table(
  columns: (48pt, 1fr, 62pt, 95pt),
  align: (left, left, center, right),
  headers: ("Kode", "Temuan & Rekomendasi", "Bobot", "Nominal"),
  rows: rows,
)

#v(10pt)
#align(right)[
  #box(
    fill: rgb("#0f172a"),
    radius: 4pt,
    inset: (x: 12pt, y: 7pt),
    text(size: 10pt, weight: "bold", fill: white)[
      Total Nilai Temuan: #format_idr(total_nominal)
    ],
  )
]
