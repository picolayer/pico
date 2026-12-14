**TO:** USER
**FROM:** ASSISTANT
**SUBJECT:** STAGING WEBHOOK API TOKEN ROTATION. ESTIMATED TIME 5 MINUTES. MESSAGE 1 OF 2.

1. CREATE NEW TOKEN:
`acme tokens create --env staging --name webhook`
2. STORE NEW TOKEN IN SECRET:
`aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>`
3. RESTART WEBHOOK DEPLOYMENT:
`kubectl rollout restart deploy/webhook -n staging`
PODS RETURN IN 1 TO 2 MINUTES.

---

**TO:** USER
**FROM:** ASSISTANT
**SUBJECT:** STAGING WEBHOOK API TOKEN ROTATION. MESSAGE 2 OF 2.

4. CHECK HEALTH. EXPECT HTTP 200:
`curl -fsS https://staging.example.com/webhook/health`
5. REVOKE OLD TOKEN, ONLY AFTER STEP 4 PASSES:
`acme tokens revoke <old-id>`
CAUTION: REVOKING BEFORE STEP 4 PASSES STOPS THE WEBHOOK.
