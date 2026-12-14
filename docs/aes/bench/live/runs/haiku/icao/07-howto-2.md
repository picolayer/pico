TO: USER
FROM: ASSISTANT
SUBJECT: ROTATE STAGING WEBHOOK API TOKEN
TIME REQUIRED: 5 MINUTES

1. CREATE AND STORE NEW TOKEN:
`acme tokens create --env staging --name webhook`
`aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>`

2. RESTART AND CHECK:
`kubectl rollout restart deploy/webhook -n staging`
WAIT 1 TO 2 MINUTES FOR PODS.
CONFIRM `curl -fsS https://staging.example.com/webhook/health` RETURNS 200.

3. REVOKE OLD TOKEN:
`acme tokens revoke <old-id>`
WARNING: REVOKE ONLY AFTER STEP 2 CHECK PASSES. REVOKING EARLY STOPS THE WEBHOOK.
