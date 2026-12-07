Rotate the staging webhook token in 5 steps, which take about 5 minutes. Note the old token id first, because step 5 needs it.

1. Create a new token: `acme tokens create --env staging --name webhook`
2. Store the new token in AWS Secrets Manager: `aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>`
3. Restart the webhook: `kubectl rollout restart deploy/webhook -n staging`. The pods take 1 to 2 minutes to come back.
4. Check the webhook: `curl -fsS https://staging.example.com/webhook/health` must return 200.
5. Revoke the old token: `acme tokens revoke <old-id>`

**Run step 5 only after step 4 returns 200.** If you revoke the old token earlier, the webhook stops working.
