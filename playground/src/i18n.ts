/** The languages of the playground: the guide's, English and French */
export const languages = ['en', 'fr'] as const;
export type Language = (typeof languages)[number];

export const strings = {
  en: {
    title: 'LIR playground',
    intro:
      'Pick a program or write your own, then run it. The console below shows what it prints, and asks for what it reads with entre.',
    guide: 'User guide',
    otherLanguage: 'Français',
    program: 'Program',
    mine: 'My program',
    examplesGroup: "The original's examples",
    demosGroup: 'Short programs',
    editor: 'Code',
    codeHint: 'Ctrl+Enter (⌘+Enter on a Mac) runs the program.',
    run: 'Run',
    stop: 'Stop',
    share: 'Copy a link',
    copied: 'Link copied',
    console: 'Console',
    clear: 'Clear',
    consoleHint:
      'After the ? prompt, type a line for entre, or any instruction or command: defs, liste, lance…',
    lineLabel: 'Line to send to the interpreter',
    running: 'Running…',
    waiting: 'Waiting for a line',
    ended: 'Session ended.',
    stopped: 'Stopped.',
    crashed: 'The interpreter stopped unexpectedly:',
    loading: 'Loading…',
    replace: 'Replace the code in the editor?',
    isolation:
      'This browser cannot run the playground: it needs SharedArrayBuffer, which this page could not get. Try a recent Chrome, Firefox or Safari.',
    noscript: 'The playground runs the interpreter in your browser: it needs JavaScript.',
  },
  fr: {
    title: 'Terrain de jeu LIR',
    intro:
      'Choisissez un programme ou écrivez le vôtre, puis lancez-le. La console en dessous montre ce qu’il affiche, et demande ce qu’il lit avec entre.',
    guide: 'Guide d’utilisation',
    otherLanguage: 'English',
    program: 'Programme',
    mine: 'Mon programme',
    examplesGroup: 'Exemples de l’original',
    demosGroup: 'Petits programmes',
    editor: 'Code',
    codeHint: 'Ctrl+Entrée (⌘+Entrée sur Mac) lance le programme.',
    run: 'Lancer',
    stop: 'Arrêter',
    share: 'Copier un lien',
    copied: 'Lien copié',
    console: 'Console',
    clear: 'Effacer',
    consoleHint:
      'Après l’invite ?, tapez une ligne pour entre, ou n’importe quelle instruction ou commande : defs, liste, lance…',
    lineLabel: 'Ligne à envoyer à l’interpréteur',
    running: 'En cours…',
    waiting: 'En attente d’une ligne',
    ended: 'Session terminée.',
    stopped: 'Arrêté.',
    crashed: 'L’interpréteur s’est arrêté de façon inattendue :',
    loading: 'Chargement…',
    replace: 'Remplacer le code de l’éditeur ?',
    isolation:
      'Ce navigateur ne peut pas faire tourner le terrain de jeu : il lui faut SharedArrayBuffer, que cette page n’a pas pu obtenir. Essayez un Chrome, Firefox ou Safari récent.',
    noscript: 'Le terrain de jeu fait tourner l’interpréteur dans votre navigateur : il lui faut JavaScript.',
  },
} satisfies Record<Language, Record<string, string>>;
