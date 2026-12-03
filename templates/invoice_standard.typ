#import "components/header.typ": report_header
#import "components/footer.typ": report_footer
#import "components/tables.typ": confidential_watermark, format_idr, styled_table

#let payload = json("/data.json")
#let meta = payload.at("document_metadata", default: (:))
#let layout = payload.at("layout_options", default: (:))
#let data = payload.at("data", default: payload)

#let doc_title = meta.at("title", default: "Invoice")
#let doc_author = meta.at("author", default: "IronReport Billing")
#let is_confidential = meta.at("confidential", default: false)
#let invoice_no = data.at("invoice_no", default: "INV-STANDARD")

#set document(title: doc_title, author: doc_author)
#set text(size: 9.5pt, fill: rgb("#1e293b"))
#set page(
  paper: layout.at("paper_size", default: "a4"),
  flipped: layout.at("orientation", default: "portrait") == "landscape",
  margin: (top: 2.5cm, bottom: 2.5cm, left: 2.5cm, right: 2.5cm),
  header: report_header(
    title: doc_title,
    subtitle: invoice_no,
    logo_path: data.at("logo_path", default: "/branding/logo_placeholder.svg"),
    badge: if is_confidential { "CONFIDENTIAL" } else { none },
  ),
  footer: report_footer(author: doc_author, document_no: invoice_no),
  background: confidential_watermark(enabled: is_confidential),
)

#block(
  width: 100%,
  fill: rgb("#f8fafc"),
  stroke: 0.75pt + rgb("#cbd5e1"),
  radius: 4pt,
  inset: 12pt,
)[
  #grid(
    columns: (1fr, 1fr),
    gutter: 12pt,
    [
      #text(size: 8pt, weight: "bold", fill: rgb("#64748b"))[TAGIHAN KEPADA]
      #v(3pt)
      #text(size: 12pt, weight: "bold", fill: rgb("#0f172a"))[#data.at("client", default: "-")]
    ],
    align(right)[
      #text(size: 8pt, weight: "bold", fill: rgb("#64748b"))[NOMOR INVOICE]
      #v(3pt)
      #text(size: 11pt, weight: "bold", fill: rgb("#0f172a"))[#invoice_no]
      #if "date" in data [
        \ #text(size: 8.5pt, fill: rgb("#475569"))[Tanggal: #data.at("date")]
      ]
    ],
  )
]

#v(14pt)

#let items = data.at("items", default: ())
#let rows = if items.len() > 0 {
  items.map(item => (
    [#item.at("description", default: "Layanan")],
    align(center)[#item.at("qty", default: 1)],
    align(right)[#format_idr(float(item.at("unit_price", default: 0)))],
    align(right)[#format_idr(float(item.at("subtotal", default: float(item.at("qty", default: 1)) * float(item.at("unit_price", default: 0)))))],
  ))
} else {
  (
    (
      [Tagihan Layanan — #data.at("client", default: "-")],
      align(center)[1],
      align(right)[#format_idr(float(data.at("total", default: 0)))],
      align(right)[#format_idr(float(data.at("total", default: 0)))],
    ),
  )
}

#let grand_total = if "total" in data {
  float(data.at("total"))
} else {
  items.fold(0.0, (acc, item) => acc + float(item.at("subtotal", default: float(item.at("qty", default: 1)) * float(item.at("unit_price", default: 0)))))
}

#styled_table(
  columns: (1fr, 48pt, 100pt, 105pt),
  align: (left, center, right, right),
  headers: ("Deskripsi", "Qty", "Harga Satuan", "Subtotal"),
  rows: rows,
)

#v(12pt)
#align(right)[
  #box(
    fill: rgb("#0f172a"),
    radius: 4pt,
    inset: (x: 14pt, y: 8pt),
    text(size: 11pt, weight: "bold", fill: white)[
      Total Tagihan: #format_idr(grand_total)
    ],
  )
]
