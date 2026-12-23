// Errors a developer meets: each message says what happened and what to do. `code` is stable, `hint` is the part after the dash.
export class KitError extends Error {
  constructor(code, what, hint = '') { super(hint ? `${what} - ${hint}` : what); this.name = 'KitError'; this.code = code; this.hint = hint; }
}
export const fmtBytes = (n) => n >= 1e9 ? (n / 1e9).toFixed(2) + ' GB' : n >= 1e6 ? (n / 1e6).toFixed(1) + ' MB' : (n / 1e3).toFixed(0) + ' kB';
