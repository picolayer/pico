USER, ASSISTANT, staging webhook token rotation, message 1 of 2.
Total time approximately 5 minutes.

1. Create new token:
`acme tokens create --env staging --name webhook`

2. Store new token:
`aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>`

3. Restart webhook. Pods return in 1 to 2 minutes:
`kubectl rollout restart deploy/webhook -n staging`

USER, ASSISTANT, staging webhook token rotation, message 2 of 2.

4. Check health. Must return 200:
`curl -fsS https://staging.example.com/webhook/health`

5. Revoke old token:
`acme tokens revoke <old-id>`

CAUTION. Execute step 5 only after step 4 returns 200. If step 5 is executed early, the webhook stops working.

REQUEST: report the step 4 result if it is not 200.
