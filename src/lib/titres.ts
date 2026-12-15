// Lecture d'un titre Markdown sans expression régulière à retours multiples : sur une ligne faite
// de milliers d'espaces, celles-ci figeaient la fenêtre.

/** Texte d'un titre sans les espaces ni les `#` qui le ferment. `colles` : même collés au texte. */
export function sansFermeture(titre: string, colles = false): string {
  const net = titre.trim();
  let fin = net.length;
  while (fin > 0 && net[fin - 1] === "#") fin--;
  if (fin === net.length || (!colles && (fin === 0 || !/\s/.test(net[fin - 1])))) return net;
  return net.slice(0, fin).trimEnd();
}
