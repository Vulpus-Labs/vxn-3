// The manual's helpers. Included files don't see vxn-3-manual.typ's
// definitions, so it and each chapter import these.
#import "generated/regions.typ": regions

/// A control's legend as printed on the faceplate: `#legend[DECAY]`.
#let legend(body) = text(font: "Jost*", size: 0.85em, tracking: 0.6pt, upper(body))

/// A crop of the editor as it draws: `region` from generated/regions.typ
/// (plate, header, mixer, voice, fx, bus), with voice `page`'s panel (0
/// is the kick, 1 the snare), or the echo's page when `echo` is set. The
/// renders are the editor test `manual_figures`'s.
#let faceplate(region, page: 0, echo: false, width: 100%, caption: none) = {
  let r = regions.at(region)
  let file = if echo { "echo" } else { "page" + str(page) }
  let img = "/target/manual/figures/" + file + ".png"
  let body = layout(size => {
    let w = if type(width) == ratio { size.width * width } else { width }
    let s = w / r.w
    box(width: w, height: r.h * s, clip: true, radius: 3pt,
      place(top + left, dx: -r.x * s, dy: -r.y * s, image(img, width: 1120 * s, height: 640 * s)))
  })
  figure(body, caption: caption)
}
