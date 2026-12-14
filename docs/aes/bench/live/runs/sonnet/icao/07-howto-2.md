USER, ASSISTANT. STAGING WEBHOOK TOKEN ROTATION.

Duration approximately 5 minutes. Five steps, in order.

STEP 1. Create new token.
`acme tokens create --env staging --name webhook`
Note the old token ID for step 5.

STEP 2. Store new token.
`aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>`

STEP 3. Restart webhook.
`kubectl rollout restart deploy/webhook -n staging`
Pods return in 1 to 2 minutes.

STEP 4. Check health.
`curl -fsS https://staging.example.com/webhook/health`
Must return 200.

STEP 5. Revoke old token.
`acme tokens revoke <old-id>`

CAUTION. Revoke only after step 4 returns 200. Revoking earlier stops the webhook.

If step 4 does not return 200, do not revoke. REPORT the output and STANDBY.
