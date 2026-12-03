#let format_idr(amount) = {
  let rounded = int(calc.round(amount))
  let negative = rounded < 0
  let digits = str(calc.abs(rounded))
  let len = digits.len()
  let parts = ()
  let i = 0
  while i < len {
    let rem = len - i
    let chunk_size = if calc.rem(rem, 3) == 0 { 3 } else { calc.rem(rem, 3) }
    parts.push(digits.slice(i, i + chunk_size))
    i = i + chunk_size
  }
  let formatted = parts.join(".")
  if negative { "-Rp " + formatted } else { "Rp " + formatted }
}

#let severity_badge(level) = {
  let upper = upper(str(level))
  let (bg, fg) = if upper == "TINGGI" or upper == "HIGH" {
    (rgb("#fee2e2"), rgb("#991b1b"))
  } else if upper == "SEDANG" or upper == "MEDIUM" {
    (rgb("#fef3c7"), rgb("#92400e"))
  } else {
    (rgb("#dcfce7"), rgb("#166534"))
  }

  box(
    fill: bg,
    inset: (x: 6pt, y: 2.5pt),
    radius: 3pt,
    text(size: 7.5pt, weight: "bold", fill: fg)[#upper],
  )
}

#let confidential_watermark(enabled: false) = {
  if enabled {
    place(
      center + horizon,
      rotate(
        -35deg,
        text(
          size: 54pt,
          weight: "bold",
          fill: rgb(220, 38, 38, 18),
        )[RAHASIA],
      ),
    )
  }
}

#let styled_table(columns: auto, align: auto, headers: (), rows: ()) = {
  table(
    columns: columns,
    align: align,
    inset: (x: 7pt, y: 6pt),
    stroke: (x: none, y: 0.5pt + rgb("#e2e8f0")),
    fill: (_, y) => if y == 0 {
      rgb("#0f172a")
    } else if calc.rem(y, 2) == 0 {
      rgb("#f8fafc")
    } else {
      white
    },
    table.header(
      ..headers.map(h => text(size: 8.5pt, weight: "bold", fill: white)[#h])
    ),
    ..rows.flatten(),
  )
}
