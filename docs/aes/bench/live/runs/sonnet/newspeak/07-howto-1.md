**Staging webhook token change: five minutes.**

1. Make newtoken:
`acme tokens create --env staging --name webhook`

2. Store newtoken:
`aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>`

3. Restart webhook:
`kubectl rollout restart deploy/webhook -n staging`
Pods need one to two minutes. Wait.

4. Check webhook:
`curl -fsS https://staging.example.com/webhook/health`
It must give 200. Unless 200, do not go on.

5. Revoke oldtoken:
`acme tokens revoke <old-id>`
Do this only after step 4 is good. Revoke before step 4 is doubleplusungood: webhook stops.
