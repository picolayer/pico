**TO:** USER
**FROM:** ASSISTANT
**SUBJECT:** ROTATE STAGING WEBHOOK API TOKEN. TIME 5 MINUTES. MESSAGE 1 OF 2.

1. CREATE NEW TOKEN: `acme tokens create --env staging --name webhook`
2. STORE NEW TOKEN: `aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>`
3. RESTART WEBHOOK: `kubectl rollout restart deploy/webhook -n staging`. PODS TAKE 1 TO 2 MINUTES.

---

**TO:** USER
**FROM:** ASSISTANT
**SUBJECT:** ROTATE STAGING WEBHOOK API TOKEN. MESSAGE 2 OF 2.

4. CHECK HEALTH: `curl -fsS https://staging.example.com/webhook/health` MUST RETURN HTTP 200.
5. REVOKE OLD TOKEN: `acme tokens revoke <old-id>`. DO THIS ONLY AFTER STEP 4 PASSES. OTHERWISE THE WEBHOOK STOPS WORKING.
