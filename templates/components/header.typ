#let report_header(
  title: "",
  subtitle: none,
  logo_path: "/branding/logo_placeholder.svg",
  badge: none,
) = {
  grid(
    columns: (auto, 1fr, auto),
    gutter: 12pt,
    align: horizon,
    image(logo_path, width: 108pt),
    [
      #text(size: 11pt, weight: "bold", fill: rgb("#0f172a"))[#title]
      #if subtitle != none [
        \ #text(size: 8.5pt, fill: rgb("#475569"))[#subtitle]
      ]
    ],
    if badge != none {
      box(
        fill: rgb("#fef2f2"),
        stroke: 0.6pt + rgb("#dc2626"),
        inset: (x: 7pt, y: 3pt),
        radius: 3pt,
        text(size: 7.5pt, weight: "bold", fill: rgb("#b91c1c"))[#badge],
      )
    },
  )
  v(4pt)
  line(length: 100%, stroke: 0.75pt + rgb("#cbd5e1"))
}
