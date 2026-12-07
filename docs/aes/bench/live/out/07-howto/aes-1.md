Rotating the staging webhook token takes about 5 minutes and five commands.

1. Create the new token: `acme tokens create --env staging --name webhook`
2. Store the new token in AWS Secrets Manager: `aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>`
3. Restart the webhook: `kubectl rollout restart deploy/webhook -n staging`. The pods take 1 to 2 minutes to come back.
4. Check the health endpoint: `curl -fsS https://staging.example.com/webhook/health`. It must return 200.
5. Revoke the old token: `acme tokens revoke <old-id>`.

**Run step 5 only after step 4 returns 200.** If you revoke the old token first, the webhook stops working.
