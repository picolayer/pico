// The page's only script: the waitlist form, sent without leaving the page, and the prompt in the
// panel typing itself out. Without it, the form still posts, and the waitlist's Apps Script answers
// with a page of its own (apps-script/waitlist.ts).
import { MESSAGES, parseSignup, type Problem } from './signup'

const NETWORK = 'Your signup did not go through. Check your connection and try again.'

function waitlist(form: HTMLFormElement) {
  const box = form.parentElement!
  const email = form.querySelector<HTMLInputElement>('#email')!
  const emailError = form.querySelector<HTMLElement>('#email-error')!
  const formError = form.querySelector<HTMLElement>('.form-error')!
  const button = form.querySelector<HTMLButtonElement>('button[type=submit]')!
  const done = box.querySelector<HTMLElement>('.done')!

  const show = (el: HTMLElement, text: string | null) => {
    el.textContent = text ?? ''
    el.hidden = !text
  }
  const fieldProblem = (text: string | null) => {
    show(emailError, text)
    email.setAttribute('aria-invalid', String(Boolean(text)))
  }
  // Once an error shows, it clears as soon as the address is fixed.
  email.addEventListener('input', () => {
    if (email.getAttribute('aria-invalid') === 'true' && typeof check() !== 'string') fieldProblem(null)
  })
  const fields = () => Object.fromEntries([...new FormData(form)].map(([k, v]) => [k, String(v)]))
  const check = () => parseSignup(fields(), new Date())

  form.addEventListener('submit', async (event) => {
    event.preventDefault()
    show(formError, null)
    const local = check()
    if (local === 'invalid_email') {
      fieldProblem(MESSAGES.invalid_email)
      email.focus()
      return
    }
    fieldProblem(null)
    if (typeof local === 'string' && local !== 'bot') return show(formError, MESSAGES[local])

    button.disabled = true
    button.textContent = 'Joining…'
    try {
      // A plain form body and no headers of our own: a "simple" request, which Google's address
      // takes from another site without asking first. It answers 200 either way; the body says.
      const res = await fetch(form.action, { method: 'POST', body: new URLSearchParams({ ...fields(), reply: 'json' }) })
      const body = (await res.json().catch(() => null)) as { ok?: boolean; error?: Problem; message?: string } | null
      if (body?.ok === true) {
        box.querySelector<HTMLElement>('[data-email]')!.textContent = email.value.trim()
        form.hidden = true
        done.hidden = false
        done.focus()
        return
      }
      const message = (body?.error && MESSAGES[body.error]) || body?.message || NETWORK
      if (body?.error === 'invalid_email') {
        fieldProblem(message)
        email.focus()
      } else show(formError, message)
    } catch {
      show(formError, NETWORK)
    } finally {
      button.disabled = false
      button.textContent = 'Join the waitlist'
    }
  })

  // "Join the waitlist" anywhere on the page goes to the form, ready to type in.
  for (const link of document.querySelectorAll<HTMLAnchorElement>('[data-join]'))
    link.addEventListener('click', () => {
      if (!form.hidden) setTimeout(() => email.focus({ preventScroll: true }), 0)
    })
}

/** Types the panel's prompt out once it's in view, as someone would. */
function typePrompt(el: HTMLElement) {
  const text = el.dataset.type ?? ''
  if (!text || matchMedia('(prefers-reduced-motion: reduce)').matches) return
  el.textContent = ''
  const seen = new IntersectionObserver((entries) => {
    if (!entries.some((e) => e.isIntersecting)) return
    seen.disconnect()
    let i = 0
    const next = () => {
      el.textContent = text.slice(0, ++i)
      if (i < text.length) setTimeout(next, 28 + Math.random() * 50)
    }
    setTimeout(next, 500)
  })
  seen.observe(el)
}

const form = document.querySelector<HTMLFormElement>('[data-waitlist]')
if (form) waitlist(form)
const prompt = document.querySelector<HTMLElement>('.prompt-text')
if (prompt) typePrompt(prompt)
