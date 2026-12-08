USER, ASSISTANT. STAGING WEBHOOK TOKEN ROTATION.

Duration about 5 minutes. 5 steps. Execute in order.

STEP 1. Create new token:
`acme tokens create --env staging --name webhook`

STEP 2. Store new token:
`aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>`

STEP 3. Restart deployment:
`kubectl rollout restart deploy/webhook -n staging`
Pods return in 1 to 2 minutes.

STEP 4. Check health:
`curl -fsS https://staging.example.com/webhook/health`
Must return 200.

STEP 5. Revoke old token:
`acme tokens revoke <old-id>`

CAUTION. Revoke only after step 4 returns 200. If revoked earlier, webhook stops working.

REQUEST: REPORT when step 4 is complete.
