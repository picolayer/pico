// Pico's waitlist: saves each signup as a row in this Sheet's "Waitlist" tab.
// Generated from website/apps-script/waitlist.ts by `bun run apps-script`. Change that file, not
// this one. How to set it up: website/README.md, "To go live".

/** Asks Google for this one Sheet only, not all of the account's Sheets. @OnlyCurrentDoc */
// src/signup.ts
var ROLES = {
  engineer: "Software engineer",
  lead: "Engineering lead or manager",
  founder: "Founder",
  product: "Designer or product manager",
  other: "Something else"
};
var MESSAGES = {
  invalid_email: "Enter an email address, like name@example.com.",
  invalid_name: "Keep your name under 100 characters.",
  invalid_role: "Pick one of the roles in the list, or leave it empty.",
  too_large: "That is more than the form takes. Shorten your name and try again.",
  busy: "A lot of people are signing up right now. Try again in a minute.",
  store_failed: "Your signup did not save. Try again in a minute."
};
var MAX_BODY = 4096;
var HONEYPOT = "website";
var EMAIL = /^[^\s@]+@[^\s@.]+(\.[^\s@.]+)+$/;
var INVISIBLE = /[\u0000-\u001f\u007f-\u009f\u200b-\u200f\u2028-\u202e\u2060-\u2064\ufeff]/g;
function parseSignup(fields, now) {
  if ((fields[HONEYPOT] ?? "").trim() !== "")
    return "bot";
  const email = (fields.email ?? "").replace(INVISIBLE, "").trim().toLowerCase();
  if (email.length > 254 || !EMAIL.test(email))
    return "invalid_email";
  const name = (fields.name ?? "").replace(INVISIBLE, "").replace(/\s+/g, " ").trim();
  if (name.length > 100)
    return "invalid_name";
  const role = (fields.role ?? "").trim();
  if (role !== "" && !Object.prototype.hasOwnProperty.call(ROLES, role))
    return "invalid_role";
  const source = (fields.source ?? "").trim();
  return {
    email,
    name: name || null,
    role: role ? role : null,
    source: /^[a-z-]{1,20}$/.test(source) ? source : null,
    at: now.toISOString()
  };
}

// apps-script/waitlist.ts
var SHEET = "Waitlist";
var HEADER = ["Joined", "Email", "Name", "Role", "Source"];
function doPost(e) {
  const fields = e?.parameter ?? {};
  const problem = signUp(fields, e?.postData?.length ?? 0, new Date);
  return fields.reply === "json" ? json(problem) : page(problem);
}
function doGet() {
  return ContentService.createTextOutput("Pico's waitlist is running. Sign up on the Pico website.").setMimeType(ContentService.MimeType.TEXT);
}
function signUp(fields, length, now) {
  if (length > MAX_BODY)
    return "too_large";
  const signup = parseSignup(fields, now);
  if (signup === "bot")
    return null;
  if (typeof signup === "string")
    return signup;
  const lock = LockService.getScriptLock();
  if (!lock.tryLock(1e4))
    return "busy";
  try {
    add(sheet(), signup);
    return null;
  } catch (err) {
    console.error(`waitlist: the sheet failed: ${err instanceof Error ? err.message : String(err)}`);
    return "store_failed";
  } finally {
    lock.releaseLock();
  }
}
function sheet() {
  const book = SpreadsheetApp.getActiveSpreadsheet();
  if (!book)
    throw new Error("the script is not part of a Sheet: create it from the Sheet, with Extensions, then Apps Script");
  return book.getSheetByName(SHEET) ?? book.insertSheet(SHEET);
}
function add(sheet, signup) {
  const last = sheet.getLastRow();
  if (last === 0)
    sheet.appendRow(HEADER);
  const emails = last > 1 ? sheet.getRange(2, 2, last - 1, 1).getValues().map(([email]) => String(email).toLowerCase()) : [];
  if (emails.includes(signup.email))
    return "exists";
  sheet.appendRow(row(signup));
  return "added";
}
function row(signup) {
  return [new Date(signup.at), text(signup.email), text(signup.name ?? ""), signup.role ? ROLES[signup.role] : "", text(signup.source ?? "")];
}
var text = (value) => /^[=+\-@]/.test(value) ? `'${value}` : value;
function json(problem) {
  const body = problem ? { ok: false, error: problem, message: MESSAGES[problem] } : { ok: true };
  return ContentService.createTextOutput(JSON.stringify(body)).setMimeType(ContentService.MimeType.JSON);
}
function page(problem) {
  const [title, text] = problem ? ["That didn't go through.", `${MESSAGES[problem]} Go back to the Pico site to try again.`] : ["You're on the list.", "We'll email you when there's a place for you. Go back to return to the Pico site."];
  const html = `<!doctype html><meta name="viewport" content="width=device-width, initial-scale=1"><style>
body{margin:0;min-height:100vh;display:grid;place-items:center;background:#000;color:#f4f4f6;font:16px/1.5 -apple-system,BlinkMacSystemFont,"Segoe UI",sans-serif}
main{max-width:28rem;padding:2rem;text-align:center}h1{margin:0 0 .25rem;font-size:1.375rem;font-weight:650}p{margin:0;color:#9b9ca6}
</style><main><h1>${title}</h1><p>${text}</p></main>`;
  return HtmlService.createHtmlOutput(html).setTitle("Pico waitlist");
}
