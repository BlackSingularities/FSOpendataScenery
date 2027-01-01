// Ekran aktywacji (donationware): adres e-mail → kod z maila. Ten sam plik w FS Addon Toolkit
// i FS Opendata Scenery – zmieniaj go razem w obu. Stan dostępu trzyma backend (src-tauri/src/access.rs),
// który bez dostępu odrzuca polecenia, więc ten ekran jest tylko jego twarzą.

const TEXT = {
  pl: {
    lead: 'Wpisz adres e-mail, który ma dostęp. Przyjdzie na niego 6-cyfrowy kod.',
    checking: 'Sprawdzanie dostępu…',
    email: 'E-mail', emailPh: 'np. jan@example.com', send: 'Wyślij kod', have: 'Mam już kod',
    codeLead: 'Wpisz kod z maila wysłanego na {0}. Jest ważny 15 minut.', codeHave: 'Wpisz kod z maila dla adresu {0}.',
    code: 'Kod z maila (6 cyfr)', activate: 'Aktywuj', again: 'Wyślij nowy kod', change: 'Zmień adres', wait: 'Chwileczkę…',
    title: 'Aplikacja dla wspierających: pobierzesz ją swobodnie, a kod z maila ją aktywuje',
    about: 'Aplikację może pobrać każdy, ale bez kodu nie da się jej aktywować. Dostęp dostają osoby, które wsparły projekt. Przy wsparciu wpisz w wiadomości swój adres e-mail albo wyślij go na kontakt@redzikowski.com. Dopisuję go ręcznie, zwykle w ciągu doby.',
    coffee: 'Postaw kawę', site: 'Jak dostać dostęp',
    four: 'Jeden dostęp, cztery aplikacje',
    fourD: 'Ten sam dostęp działa w aplikacjach LiDAR Terrain Manager, OpenTakeoff, FS Addon Toolkit i FS Opendata Scenery. Kod wpisany w jednej odblokowuje pozostałe na tym komputerze.',
    why: 'Dlaczego nie po prostu za darmo?',
    whyD: 'Robię te aplikacje sam, po godzinach. Wkładałem w nie mnóstwo czasu bez żadnego zwrotu, a w zamian często dostawałem negatywne oceny. W takiej formie ta praca przestała być tego warta, więc rozwijam je dalej dla osób, które ją wspierają.',
    update: 'Sprawdź aktualizacje', feedback: 'Zgłoś problem',
    badEmail: 'Wpisz swój adres e-mail.', badCode: 'Kod ma 6 cyfr.',
    offline: 'Brak połączenia z redzikowski.com. Sprawdź internet i spróbuj ponownie.',
    'not-supporter': 'Ten adres nie ma jeszcze dostępu. Wesprzyj projekt i podaj adres w wiadomości albo napisz na kontakt@redzikowski.com.',
    'access-ended': 'Twój dostęp się skończył. Wesprzyj projekt, żeby go odnowić, albo napisz na kontakt@redzikowski.com.',
    expired: 'Kod wygasł. Poproś o nowy.', wrong: 'Zły kod. Sprawdź najnowszy e-mail i wpisz 6 cyfr jeszcze raz.',
    auth: 'Dostęp na tym komputerze wygasł albo został wylogowany. Wpisz kod ponownie.', limit: 'Za dużo prób. Spróbuj ponownie za 15 minut.',
    other: 'Serwer odrzucił zapytanie. Spróbuj ponownie później.',
    row: 'Dostęp dla wspierających', rowD: 'Aktywny dla {0}. Działa też w LiDAR Terrain Managerze i pozostałych aplikacjach do MSFS na tym komputerze.', rowNone: 'Aplikacja działa teraz bez kodu.',
    signOut: 'Wyloguj', signOutQ: 'Wylogować ten komputer?', signOutD: 'Wszystkie cztery aplikacje do MSFS na tym komputerze poproszą znowu o kod z maila.', cancel: 'Anuluj',
  },
  en: {
    lead: 'Enter the e-mail address that has access. A 6-digit code will be sent to it.',
    checking: 'Checking access…',
    email: 'E-mail', emailPh: 'e.g. jane@example.com', send: 'Send code', have: 'I already have a code',
    codeLead: 'Enter the code from the e-mail sent to {0}. It is valid for 15 minutes.', codeHave: 'Enter the code from the e-mail for {0}.',
    code: 'Code from the e-mail (6 digits)', activate: 'Activate', again: 'Send a new code', change: 'Change address', wait: 'Please wait…',
    title: 'Made for supporters: free to download, activated with a code sent by e-mail',
    about: 'Anyone can download the app, but it cannot be activated without a code. Access is for people who have supported the project. Put your e-mail address in the message when you support, or send it to kontakt@redzikowski.com. I add it by hand, usually within a day.',
    coffee: 'Buy me a coffee', site: 'How to get access',
    four: 'One access, four apps',
    fourD: 'The same access works in LiDAR Terrain Manager, OpenTakeoff, FS Addon Toolkit and FS Opendata Scenery. A code entered in one unlocks the others on this computer.',
    why: 'Why not simply free?',
    whyD: 'I make these apps alone, after hours. I put a great deal of time into them with nothing in return, and often got negative ratings instead. In that form the work was no longer worth it, so I keep developing them for the people who support it.',
    update: 'Check for updates', feedback: 'Report a problem',
    badEmail: 'Enter your e-mail address.', badCode: 'The code has 6 digits.',
    offline: 'Cannot reach redzikowski.com. Check your internet connection and try again.',
    'not-supporter': 'This address has no access yet. Support the project and put the address in the message, or write to kontakt@redzikowski.com.',
    'access-ended': 'Your access has ended. Support the project to renew it, or write to kontakt@redzikowski.com.',
    expired: 'The code has expired. Ask for a new one.', wrong: 'Wrong code. Check the latest e-mail and enter the 6 digits again.',
    auth: 'Access on this computer has expired or was signed out. Enter a code again.', limit: 'Too many attempts. Try again in 15 minutes.',
    other: 'The server rejected the request. Try again later.',
    row: 'Supporter access', rowD: 'Active for {0}. It also works in LiDAR Terrain Manager and the other MSFS apps on this computer.', rowNone: 'The app currently works without a code.',
    signOut: 'Sign out', signOutQ: 'Sign out this computer?', signOutD: 'All four MSFS apps on this computer will ask for a code from an e-mail again.', cancel: 'Cancel',
  },
};

let o = null;
let user = '';
const tx = (key, arg = '') => (TEXT[o.lang()] || TEXT.en)[key].replace('{0}', arg);
const esc = (s) => String(s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const why = (e) => {
  const code = e?.code;
  if (code && code in TEXT.en) return tx(code);
  return e?.message || tx('other');
};

const RECHECK = 6 * 3600 * 1000;
const RETRY = 30 * 1000;

/**
 * Czeka, aż aplikacja będzie odblokowana. Przy ważnym dostępie wraca od razu, a serwer pyta w tle.
 * @param {{invoke: Function, appName: string, lang: () => string, setLang: (l: string) => void, openUrl: (u: string) => void,
 *   feedback: () => void, update: () => void, dialog: Function, data?: {text: () => string, label: () => string, run: () => void}}} options
 */
export async function requireAccess(options) {
  o = options;
  const first = await o.invoke('access_state');
  user = first.email;
  if (first.state !== 'open') await screen(first.email);
  const recheck = async () => {
    const r = await o.invoke('access_check').catch(() => null);
    // dostęp cofnięty w trakcie pracy: backend już odrzuca polecenia, interfejs zaczyna od ekranu aktywacji
    if (r && r.state !== 'open') { sessionStorage.setItem('access-reason', JSON.stringify(r)); location.reload(); }
    else if (r) user = r.email;
  };
  if (first.state === 'open') recheck();
  setInterval(recheck, RECHECK);
}

function screen(email) {
  return new Promise((done) => {
    const root = document.createElement('div');
    root.id = 'access';
    document.body.append(root);
    const st = { step: 'checking', email, code: '', sent: false, busy: false, error: '', offline: false, asked: 0, running: false };
    try {
      const r = JSON.parse(sessionStorage.getItem('access-reason') || 'null');
      if (r?.code) st.error = why(r);
    } catch { /* uszkodzony wpis – bez komunikatu */ }
    sessionStorage.removeItem('access-reason');

    // skróty klawiszowe aplikacji czekają na odblokowanie; okna dialogowe działają normalnie
    const keys = (e) => { if (!e.target.closest?.('.dialog-wrap, .rfb-backdrop') && !document.querySelector('.dialog-wrap')) e.stopImmediatePropagation(); };
    window.addEventListener('keydown', keys, true);

    const q = (s) => root.querySelector(s);
    const keep = () => { st.email = q('#ac-email')?.value ?? st.email; st.code = q('#ac-code')?.value ?? st.code; };
    const draw = (focus = true) => {
      const form = st.step === 'checking' ? `<p class="muted">${esc(tx('checking'))}</p>`
        : st.step === 'email' ? `<p class="muted">${esc(tx('lead'))}</p>
          <label for="ac-email">${esc(tx('email'))}</label>
          <input class="inp" id="ac-email" type="email" autocomplete="email" spellcheck="false" placeholder="${esc(tx('emailPh'))}" value="${esc(st.email)}">`
        : `<p class="muted">${esc(tx(st.sent ? 'codeLead' : 'codeHave', st.email))}</p>
          <label for="ac-code">${esc(tx('code'))}</label>
          <input class="inp mono" id="ac-code" inputmode="numeric" autocomplete="one-time-code" maxlength="12" placeholder="123456" value="${esc(st.code)}">`;
      const off = st.busy ? 'disabled' : '';
      const buttons = st.step === 'checking' ? ''
        : st.step === 'email' ? `<button class="btn primary" ${off}>${esc(tx(st.busy ? 'wait' : 'send'))}</button><button class="btn" type="button" data-a="have" ${off}>${esc(tx('have'))}</button>`
        : `<button class="btn primary" ${off}>${esc(tx(st.busy ? 'wait' : 'activate'))}</button><button class="btn" type="button" data-a="again" ${off}>${esc(tx('again'))}</button><button class="btn ghost" type="button" data-a="back" ${off}>${esc(tx('change'))}</button>`;
      const data = o.data?.text();
      root.innerHTML = `<div class="ac-wrap">
        <form class="ac-card" novalidate>
          <img src="assets/icon.png" alt="" width="48" height="48">
          <h1>${esc(o.appName)}</h1>
          ${form}
          <div class="ac-err" role="alert">${esc(st.error)}</div>
          <div class="ac-row">${buttons}</div>
          <div class="ac-foot">${['pl', 'en'].map((l) => `<button type="button" data-l="${l}" class="btn sm ${o.lang() === l ? '' : 'ghost'}" aria-pressed="${o.lang() === l}">${l.toUpperCase()}</button>`).join('')}
            <button class="btn sm ghost" type="button" data-a="update">${esc(tx('update'))}</button><button class="btn sm ghost" type="button" data-a="feedback">${esc(tx('feedback'))}</button></div>
        </form>
        <div class="ac-card">
          <h2>${esc(tx('title'))}</h2><p>${esc(tx('about'))}</p>
          <div class="ac-row"><button class="btn primary" type="button" data-u="https://buycoffee.to/adamredzikowski">${esc(tx('coffee'))}</button><button class="btn primary" type="button" data-u="https://paypal.me/AdamRedzikowski">PayPal</button><button class="btn" type="button" data-u="https://redzikowski.com/msfs-map">${esc(tx('site'))}</button></div>
          <h3>${esc(tx('four'))}</h3><p>${esc(tx('fourD'))}</p>
          <h3>${esc(tx('why'))}</h3><p>${esc(tx('whyD'))}</p>
          ${data ? `<div class="ac-data"><p>${esc(data)}</p>${o.data.run ? `<button class="btn sm" type="button" data-a="data">${esc(o.data.label())}</button>` : ''}</div>` : ''}
        </div></div>`;
      if (focus) q('#ac-email, #ac-code')?.focus();
    };

    const open = (r) => {
      clearInterval(timer);
      window.removeEventListener('keydown', keys, true);
      user = r.email;
      root.remove();
      done();
    };
    const ask = async () => {
      if (st.running) return;
      st.running = true;
      st.asked = Date.now();
      const r = await o.invoke('access_check').catch((e) => ({ state: 'offline', code: '', message: String(e) }));
      st.running = false;
      if (!root.isConnected) return;
      if (r.state === 'open') { open(r); return; }
      st.offline = r.state === 'offline';
      // wpisywany już adres albo kod zostaje bez zmian
      if (st.step === 'checking') {
        st.step = 'email';
        if (r.code) st.error = why(r);
        draw();
      }
    };
    const act = async (work) => {
      st.busy = true; st.error = ''; draw(false);
      try { await work(); } catch (e) { st.error = why(e); }
      st.busy = false;
      if (root.isConnected) draw();
    };
    const emailOk = () => {
      st.email = st.email.trim().toLowerCase();
      if (/^[^\s@]+@[^\s@]+\.[^\s@.]+$/.test(st.email)) return true;
      st.error = tx('badEmail'); draw();
      return false;
    };
    const send = () => emailOk() && act(async () => {
      await o.invoke('access_send', { email: st.email });
      st.step = 'code'; st.sent = true; st.code = '';
    });
    root.addEventListener('submit', (e) => {
      e.preventDefault();
      if (st.busy) return;
      keep();
      if (st.step === 'email') { send(); return; }
      const code = st.code.replace(/\D/g, '');
      if (code.length !== 6) { st.error = tx('badCode'); draw(); return; }
      act(async () => open(await o.invoke('access_verify', { email: st.email, code })));
    });
    root.addEventListener('click', (e) => {
      const b = e.target.closest('button');
      if (!b) return;
      keep();
      if (b.dataset.u) o.openUrl(b.dataset.u);
      else if (b.dataset.l) { o.setLang(b.dataset.l); st.error = ''; draw(false); }
      else if (b.dataset.a === 'have') { if (emailOk()) { st.step = 'code'; st.sent = false; st.error = ''; draw(); } }
      else if (b.dataset.a === 'again') send();
      else if (b.dataset.a === 'back') { st.step = 'email'; st.error = ''; draw(); }
      else if (b.dataset.a === 'update') o.update();
      else if (b.dataset.a === 'feedback') o.feedback();
      else if (b.dataset.a === 'data') o.data.run();
    });
    // kod wpisany w innej aplikacji odblokowuje też tę; bez sieci ponawiamy co pół minuty
    const timer = setInterval(async () => {
      if ((st.offline && Date.now() - st.asked > RETRY) || (await o.invoke('access_found').catch(() => false))) ask();
    }, 2000);
    draw();
    ask();
  });
}

/** Wiersz w ustawieniach: treść do szablonu i podpięcie przycisku. */
export const accessRow = () => ({
  title: esc(tx('row')),
  text: esc(user ? tx('rowD', user) : tx('rowNone')),
  button: user ? `<button class="btn sm" id="st-signout">${esc(tx('signOut'))}</button>` : '',
});
export function bindAccessRow() {
  const b = document.getElementById('st-signout');
  if (!b) return;
  b.onclick = async () => {
    const ok = await o.dialog({ title: tx('signOutQ'), body: `<div>${esc(tx('signOutD'))}</div>`, actions: [{ label: tx('cancel'), value: false }, { label: tx('signOut'), kind: 'primary', value: true }] });
    if (ok !== true) return;
    await o.beforeReload?.();
    await o.invoke('access_sign_out').catch(() => {});
    location.reload();
  };
}
