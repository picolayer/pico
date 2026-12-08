**USER, CLAUDE, STAGING WEBHOOK TOKEN ROTATION, MESSAGE 1 OF 2**
Total time: 5 minutes.

1. Create new token:
   `acme tokens create --env staging --name webhook`
2. Store new token:
   `aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>`
3. Restart webhook:
   `kubectl rollout restart deploy/webhook -n staging`
   Pods return in 1 to 2 minutes.

---

**USER, CLAUDE, STAGING WEBHOOK TOKEN ROTATION, MESSAGE 2 OF 2**

4. Check health:
   `curl -fsS https://staging.example.com/webhook/health`
   Expect HTTP 200.
5. Revoke old token:
   `acme tokens revoke <old-id>`
6. CAUTION: Run step 5 only after step 4 returns HTTP 200. If you revoke earlier, the webhook stops working.

REPORT step 4 result if not HTTP 200.
