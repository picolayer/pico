Rotate staging webhook token. Five minutes.

1. New token:
`acme tokens create --env staging --name webhook`

2. Store it:
`aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>`

3. Restart:
`kubectl rollout restart deploy/webhook -n staging`
Pods take 1 to 2 minutes.

4. Check:
`curl -fsS https://staging.example.com/webhook/health`
Must return 200.

5. Revoke old token:
`acme tokens revoke <old-id>`
Only after step 4 passes. Else webhook stops working.
