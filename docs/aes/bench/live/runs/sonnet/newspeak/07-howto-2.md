Staging webhook token rotate: five steps, five minutes.

1. Make newtoken:
`acme tokens create --env staging --name webhook`

2. Store newtoken:
`aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>`

3. Restart webhook. Pods comeback in one to two minutes:
`kubectl rollout restart deploy/webhook -n staging`

4. Check webhook. It must return 200:
`curl -fsS https://staging.example.com/webhook/health`

5. Revoke oldtoken:
`acme tokens revoke <old-id>`

Do step 5 only after step 4 passes. Revoke before check passes is doubleplusungood: webhook stops.
