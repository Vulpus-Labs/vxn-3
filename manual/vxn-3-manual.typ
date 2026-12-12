// vxn-3's manual. Build with manual/build.sh.
#import "helpers.typ": legend, faceplate

// The workspace's version, unless the build names the release it
// documents (`VXN3_VERSION=0.1.0 manual/build.sh`).
#let version = sys.inputs.at("version", default: toml("/Cargo.toml").workspace.package.version)
#let accent = rgb("#a8441c")

#set document(title: "vxn-3 Manual", author: "Vulpus Labs")
#set page(
  paper: "a4",
  margin: (x: 2.2cm, top: 2.4cm, bottom: 2.4cm),
  numbering: "1",
  footer: context {
    if counter(page).get().first() > 1 [
      #set text(8pt, fill: luma(110))
      vxn-3 #version #h(1fr) #counter(page).display()
    ]
  },
)
#set text(font: "Libertinus Serif", size: 10.5pt, lang: "en", region: "gb")
#set par(justify: true, leading: 0.62em, spacing: 1.1em)
#show heading: set text(font: "Jost*", weight: 500)
#show heading.where(level: 1): it => {
  pagebreak(weak: true)
  v(1.2cm)
  text(22pt, tracking: 1pt, it.body)
  v(0.2cm)
  line(length: 1.5cm, stroke: 2pt + accent)
  v(0.4cm)
}
#show heading.where(level: 2): set text(13pt)
#show heading.where(level: 3): set text(11pt)
#set heading(numbering: none)
#show raw: set text(font: "DejaVu Sans Mono", size: 9pt)
#show table: set text(9pt)
#set table(stroke: 0.4pt + luma(180), inset: (x: 5pt, y: 4pt))

// Title page.
#page(numbering: none, footer: none)[
  #v(3cm)
  #text(font: "Jost*", size: 44pt, tracking: 10pt)[VXN-3]
  #v(-0.6cm)
  #text(font: "Jost*", size: 12pt, tracking: 3pt, fill: luma(90))[HERR DOKTOR]
  #v(0.6cm)
  #line(length: 2.5cm, stroke: 3pt + accent)
  #v(1.2cm)
  #faceplate("plate")
  #v(1fr)
  #text(font: "Jost*", size: 11pt)[Manual · version #version · Vulpus Labs]
]

#page(numbering: none, footer: none)[
  #heading(outlined: false, numbering: none)[Contents]
  #outline(title: none, depth: 2)
]
#counter(page).update(1)

#include "chapters/01-introduction.typ"
#include "chapters/02-installing.typ"
#include "chapters/03-faceplate.typ"
#include "chapters/04-voices.typ"
#include "chapters/05-kits.typ"
#include "chapters/06-degrade.typ"
#include "chapters/07-effects.typ"
#include "chapters/08-notes.typ"
#include "chapters/09-outputs.typ"
#include "chapters/10-presets.typ"
#include "chapters/11-troubleshooting.typ"
#include "chapters/12-reference.typ"
