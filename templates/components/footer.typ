#let report_footer(author: "", document_no: none) = {
  line(length: 100%, stroke: 0.5pt + rgb("#cbd5e1"))
  v(4pt)
  context {
    let current = counter(page).get().first()
    let total = counter(page).final().first()
    grid(
      columns: (1fr, auto),
      align: (left, right),
      text(size: 8pt, fill: rgb("#64748b"))[
        #author#if document_no != none [ — #document_no]
      ],
      text(size: 8pt, weight: "semibold", fill: rgb("#334155"))[
        Halaman #current dari #total
      ],
    )
  }
}
