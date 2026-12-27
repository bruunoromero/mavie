# Setup guide

This puts Mavie online and on your iPhone. You do it once. Everything is free.

- **Time:** about 45 minutes. You can stop after any part and come back.
- **Use a computer** for parts 1 to 4, and the iPhone for part 5.
- **No terminal needed.**

You will collect six values and save each one in GitHub right away:

- [ ] `CLOUDFLARE_ACCOUNT_ID` (part 1)
- [ ] `CLOUDFLARE_API_TOKEN` (part 1)
- [ ] `GOOGLE_CLIENT_ID` (part 2)
- [ ] `GOOGLE_CLIENT_SECRET` (part 2)
- [ ] `OWNER_EMAIL` (part 3)
- [ ] `SESSION_SECRET` (part 3)

> Cloudflare and Google rename buttons now and then. If a name here doesn't match, pick the closest one.

> Never paste these values into a chat, an issue or a file in this repository. They go only in GitHub's secrets page.

## How to save a value

You will do this six times. Keep this page open in its own tab:

**<https://github.com/bruunoromero/mavie/settings/secrets/actions>**

1. Click **New repository secret**.
2. In **Name**, paste the name from this guide.
3. In **Secret**, paste the value.
4. Click **Add secret**.

You should see the name in the list. GitHub never shows the value again. That is normal.

---

## Part 1: Cloudflare

Cloudflare runs the app.

### 1A. Create the account

1. Open <https://dash.cloudflare.com/sign-up>.
2. Sign up. If it asks for a plan, choose **Free**.
3. Open the email Cloudflare sends you and click the link to verify your address.

If it asks you to add a website or domain, skip it. You don't need one.

### 1B. Create an empty app called `mavie`

This reserves the app's address. The real app replaces it later.

1. Open [Workers & Pages](https://dash.cloudflare.com/?to=/:account/workers-and-pages).
2. Click **Create application** (or **Create**).
3. Choose the simplest starter, **Hello World**. Don't connect a Git repository.
4. Change the name to exactly:
   ```
   mavie
   ```
5. Click **Deploy**.

You should see that `mavie` was deployed, with an address like `https://mavie.something.workers.dev`.

6. Click the address. You should see a short text such as "Hello World".
7. Copy the address into a note. It is not secret. You need it in part 2.

### 1C. Save the account ID

1. Go back to [Workers & Pages](https://dash.cloudflare.com/?to=/:account/workers-and-pages).
2. Find **Account ID**, under **Account details**.
3. Click the copy button next to it. It is 32 letters and digits.
4. [Save it](#how-to-save-a-value) in GitHub with this name:
   ```
   CLOUDFLARE_ACCOUNT_ID
   ```

Can't find it? Press `Cmd + K` (`Ctrl + K` on Windows), type `Copy account ID` and choose that result.

### 1D. Save the token

The token lets GitHub update `mavie`, and nothing else in your account.

1. Open [Account API tokens](https://dash.cloudflare.com/?to=/:account/settings/api-tokens).
2. Click **Create token**.
3. Name it `mavie deploy`.
4. Choose **Start from scratch**.
5. For the scope, choose **Specified Workers**, then select **mavie**.
6. Under **Individual Workers**, choose **Editor**.
7. Leave the expiration at **No expiration**.
8. Click **Review token**. You should see only `mavie`, with **Editor**.
9. Click **Create token**.
10. Copy the token now. Cloudflare shows it only once.
11. [Save it](#how-to-save-a-value) in GitHub with this name:
    ```
    CLOUDFLARE_API_TOKEN
    ```

**Part 1 done.** You should have two secrets in GitHub and the app's address in a note.

---

## Part 2: Google

Google handles the sign-in. Use the Google account you want to sign in to Mavie with.

### 2A. Create a project

1. Open <https://console.cloud.google.com/projectcreate>.
2. Accept the terms if Google asks.
3. In **Project name**, type `Mavie`.
4. Click **Create**.
5. Wait for it to finish, then check that the project picker at the top says **Mavie**. If not, click it and choose **Mavie**.

If Google offers a free trial or asks for a card, skip it. You don't need either.

### 2B. Fill in the sign-in screen

1. Open <https://console.cloud.google.com/auth/overview>.
2. Click **Get started**.
3. **App name:** `Mavie`. **User support email:** yours. Click **Next**.
4. **Audience:** choose **External**. Click **Next**.
5. **Contact information:** your email. Click **Next**.
6. Tick the box to agree, click **Continue**, then **Create**.

### 2C. Allow yourself in

1. Open <https://console.cloud.google.com/auth/audience>.
2. Check that **Publishing status** says **Testing**. Leave it like that. **Don't** click **Publish app**.
3. Under **Test users**, click **Add users**.
4. Type your Google address and click **Save**.

You should see your address under **Test users**.

Any other account may be stopped by a page of Google's, before it reaches Mavie's own message. Both mean the same: no access.

<details>
<summary>Why stay in "Testing"? Doesn't that expire after 7 days?</summary>

In Testing, Google lets in only the test users, which is what you want: one person.

Google's approval may expire after 7 days, but Mavie only uses it at the moment you sign in. Mavie then keeps you signed in by itself, for a year after you last used it. If you ever sign in again, Google may just ask you to confirm once more.

</details>

### 2D. Create the sign-in key

1. Open <https://console.cloud.google.com/auth/clients>.
2. Click **Create client**.
3. **Application type:** choose **Web application**.
4. **Name:** `Mavie`.
5. Leave **Authorized JavaScript origins** empty.
6. Under **Authorized redirect URIs**, click **Add URI**.
7. Paste the address from step 1B, with `/api/auth/callback` added at the end. It should look like this, with your own address:
   ```
   https://mavie.something.workers.dev/api/auth/callback
   ```
   Check: it starts with `https://`, there is only one `/` before `api`, and nothing after `callback`.
8. Click **Create**.

You should see a window with a **Client ID** and a **Client secret**. **Keep it open.** Google may not show the secret again.

9. Copy the **Client ID**. It ends in `.apps.googleusercontent.com`. [Save it](#how-to-save-a-value) with this name:
   ```
   GOOGLE_CLIENT_ID
   ```
10. Copy the **Client secret**. [Save it](#how-to-save-a-value) with this name:
    ```
    GOOGLE_CLIENT_SECRET
    ```
11. Close the window.

**Part 2 done.** You should have four secrets in GitHub.

---

## Part 3: Two more values

### 3A. Your address

1. [Save](#how-to-save-a-value) the Google address from step 2C with this name:
   ```
   OWNER_EMAIL
   ```

Write it exactly as Google shows it. Only this account can open Mavie.

### 3B. A random password

You never have to type or remember this one. Mavie uses it to keep you signed in.

1. Open your password manager's generator, or <https://bitwarden.com/password-generator/>.
2. Set the length to **64**.
3. Copy the result.
4. [Save it](#how-to-save-a-value) with this name:
   ```
   SESSION_SECRET
   ```

**Part 3 done.** You should have all six secrets in GitHub.

---

## Part 4: Put it online

1. Open <https://github.com/bruunoromero/mavie/actions/workflows/ci.yml>.
2. Click **Run workflow**.
3. Leave the branch at **main** and click the green **Run workflow** button.
4. Refresh the page and click the new run at the top.
5. Wait for **deploy** to finish. The first time can take 20 minutes, so go do something else.

You should see **Deployed** at the bottom of the run's page.

- **Not deployed**? The message names the secret to fix. Fix it, then start part 4 again. If it says there is a newer commit, just start part 4 again.
- Don't trust the green tick alone: a run is also green when it was skipped because a secret is missing or there is a newer commit.

6. Open your app's address on the computer. You should see Mavie and the button **Entrar com o Google**. If you still see "Hello World", wait five minutes and reload.

From now on, every change merged to `main` goes online by itself.

---

## Part 5: On the iPhone

1. Open your app's address in **Safari**.
2. Tap the **Share** button. If you don't see it, tap **•••** first.
3. Tap **Add to Home Screen**. You may need to scroll down.
4. If there is an **Open as Web App** switch, leave it on.
5. Tap **Add**.
6. Open **Mavie** from the Home Screen. Don't sign in from Safari: the two don't share the sign-in.
7. Tap **Entrar com o Google** and choose your account.
8. If Google says it hasn't verified the app, tap **Continue**. The app is yours.

You should see Mavie, usually on a hill. The picture, the words and the buttons depend on the day, the time and what you told Mavie before: they may ask when you will move, for example, or be on their way with you.

9. Close the app completely: swipe it away in the app switcher.
10. Open it again. You should still be signed in.
11. Mavie asks **Posso te chamar na hora certa?** Tap **Permitir notificações**, and allow them when the iPhone asks. If Mavie is asleep and doesn't ask, or you tapped **Agora não**, the same button is under the right icon at the top (**Ajustes**).
12. Tap that icon, then **Enviar um teste**. A notification should arrive within seconds.
13. Leave the notification where it is. In Mavie, close **Ajustes** with the **X**, so that you see Mavie again, then lock the iPhone.
14. Wake the iPhone and tap the notification. Mavie should open **Ajustes** by itself.
15. Tap **Enviar um teste** again, wait for the notification, but don't tap it. Close **Ajustes**, close the app completely, as in step 9, then tap the notification in Notification Center. Mavie should open on **Ajustes** again.

**Done.** Mavie is on your phone. Next comes the [week-long push test](#week-long-push-test).

---

## Week-long push test

This decides whether Mavie stays a Home Screen app or becomes a native one. It takes a week, and about five minutes of your time. The goal: at least 95% of the pushes arrive within 2 minutes.

### Start

1. On the iPhone, open **Mavie** from the Home Screen and tap the right icon at the top (**Ajustes**).
2. Tap **Enviar um teste** and check that it arrives. If not, fix that first.
3. Tap **Começar a semana de teste**.

### During the week

- **Use the phone as usual.** Let it lock, and don't keep Mavie open. About 6 pushes come each day, between 10:30 and midnight. You don't have to tap them.
- **On Home Days, Mavie also asks at 10:30 when you want to move, and calls you a few times around the time you pick, or your usual one if you don't answer.** On some days it offers something small instead, at the same times. If you tap **Mais tarde**, a call also comes half an hour after that. Around 22:00, also on Office Days, it asks whether you ate in a way that did you good, unless you already answered. A push about water can come around 13:00, 17:00 and 21:00, unless you had enough bottles by then or a call to move is close. Neither comes on a day you told Mavie that you aren't feeling well, and both wait for that half hour too. During a vacation that you turned on under **Férias** in **Ajustes**, nothing comes at all, and the test counts its own pushes as not sent. None of these pushes are part of the test or count in its result. The times are those that Mavie comes with; if you changed some under **Ajustes**, those hold instead. The test keeps its own times whatever you set.
- **Don't open Mavie on another device where you allowed its notifications.** The pushes go to the device that opened it last, so the week would stop measuring your iPhone. If it happens, open Mavie on the iPhone again.
- **Focus and Do Not Disturb** may hide a push, but it still counts as arrived. That is fine: the test is about delivery.
- **If you turn the phone off, are without internet or travel by plane,** write down when. Pushes planned in that time will count as late or lost, though it isn't Mavie's fault.
- **If Mavie says that notifications stopped arriving,** tap the button it shows and write down the day.
- **Don't set the iPhone's clock by hand.** It may be a little wrong, but changing it can falsify an arrival that Mavie hasn't reported yet. Another time zone is fine.
- **Don't stop and start the test.** Each start begins a new result, shown separately.
- Tap a few of them, to see whether opening Mavie that way feels good.
- **On day 2 or 3, check the CPU time**, as described below. Cloudflare deletes its logs after a few days.

### Compare the two kinds of push

Mavie sends its pushes in two ways. Those of the test week need Mavie to wake up on the iPhone before anything shows. All others, also **Enviar um teste**, are shown by the iPhone itself. If only the first kind comes late, that wake is the likely cause, and going native isn't the only way out.

Only the pushes of the test week are in the list under **Ver cada aviso**. For the others, compare two times yourself, a few times during the week. The table has the times that Mavie starts with. If you changed them in **Ajustes**, yours count:

| Push | Planned for |
| --- | --- |
| **Enviar um teste** | The moment you tap it |
| The question, or the offer of something small in its place, on Home Days | 10:30 |
| The first call for the time you picked, or your usual one | A quarter of an hour before it |
| The evening's question about how you ate, unless you already answered or are resting | 22:00, or later if you tapped **Mais tarde** just before or a call to move is close |
| A push about water, unless you had enough by then, are resting, or a call to move is close | 13:00, 17:00 or 21:00, or half an hour after you tapped **Mais tarde** |
| The test week's **Passei para dar um oi.** | **Previsto**, under **Ver cada aviso** |

1. Leave the notification in Notification Center, and look at the time the iPhone shows on it. A recent one says how long ago it came, so subtract that from the time now.
2. Compare that with the planned time. More than 2 minutes later is late.
3. Write down the late ones, with both times and which kind they were. Note too if one only came together with another push.

**Enviar um teste** alone proves little: the iPhone is awake while you tap. What counts are pushes that come while it has been locked for a while.

### After the week

1. Connect to the internet and open Mavie on the iPhone. Wait a few seconds: it reports any arrival it couldn't report before.
2. Tap the right icon at the top (**Ajustes**) and look under **Resultado do teste**. The big number is the share that arrived within 2 minutes. **Ver cada aviso** lists every push.
3. Take a screenshot, and write your decision in [issue #14](https://github.com/bruunoromero/mavie/issues/14).

| What the list says | What it means |
| --- | --- |
| A time under **Enviado** | When Apple accepted the push. Whether it arrived is the next column |
| A time under **Recebido** | When it reached the iPhone, even if it was locked and you didn't tap |
| **atrasado** | It arrived more than 2 minutes after the planned time |
| **não recebido** | It was sent, but the iPhone never reported it |
| **não enviado** | As far as Mavie knows, it never left. See below for why |
| **aguardando** | It isn't counted yet, because its 2 minutes aren't over |

All pushes count in the share, also the ones that were never sent. If **não enviado** is what keeps you below 95%, find out why before you decide:

- **Mavie said that notifications stopped arriving:** the iPhone had dropped them, which counts against the web app. Tap **Consertar** as soon as you see that message, and note the day.
- **Otherwise** the problem is in the backend. Going native would not help; it needs a fix first. The logs described below say "Push not sent" and why.

### Add Mavie again

The app updates itself, but the iPhone reads two things only when you add the app:

- **The icon.** It may keep an old one on the Home Screen.
- **A clear top.** An app that was added with a version from before Milestone 11 keeps a pale haze over the top of the picture, and a white clock that is hard to read over a light sky.

To get both, add Mavie again. It takes about five minutes. What you saved in Mavie stays: notes, times, settings, and the test week with its log. Only a note that you are still writing is on the phone alone, so save it first.

No pushes arrive meanwhile. While the push test runs, write down when you delete the app and when pushes arrive again, and put both times in [issue #14](https://github.com/bruunoromero/mavie/issues/14). Between midnight and 10:30 you miss no test push.

1. Open **Mavie** from the Home Screen, with internet, and wait a few seconds until you see the usual screen. It now reports the pushes that already arrived. Close it.
2. Note the time. Hold your finger on the **Mavie** icon, tap **Remover App**, then **Apagar App**, then **Apagar**. The words can be a little different for a web app. Don't choose **Remover da Tela de Início**: Mavie would stay on the phone.
3. Open your app's address in **Safari**. Don't sign in there.
4. Wait about ten seconds, then load the page again. Safari may first show an old copy of Mavie, and the iPhone would take the old settings from it.
5. Do [part 5](#part-5-on-the-iphone) again from step 2, up to step 12. If Mavie doesn't ask about notifications, the button is under the right icon at the top (**Ajustes**). When the test notification arrives, note the time again.
6. While the push test runs, look at **Semana de teste** in **Ajustes**. It still says **Em andamento**. Don't tap **Começar a semana de teste** or **Parar a semana de teste**.

### Check the CPU time

Cloudflare's free plan limits how much computing each run may use. Its documentation says 10 ms for requests and 30 seconds for the part of Mavie that sends pushes, but not clearly what holds for that part on the free plan. So look at what really happens:

1. Open [Workers & Pages](https://dash.cloudflare.com/?to=/:account/workers-and-pages) and click **mavie**.
2. Click **Observability**. Every run is in the list, and the ones that send pushes have a date and time as their message instead of an address. On Home Days, those from 10:30 and from a quarter of an hour before to a quarter of an hour after your slot, or half an hour after you tapped **Mais tarde**, are usually not about the test, and neither are those at 13:00, 17:00, 21:00 and 22:00 on any day, or at the times you set instead, so pick another.
3. Click one of those and find `cpuTimeMs`, under `$workers`. That is its CPU time in milliseconds. To see only those runs, add the filter `$workers.eventType` = `alarm`.
4. Find `outcome` there too. It should say `ok`.
5. For the whole week at once, click **Metrics** and look at **CPU time**. That mixes the test pushes with Mavie's other pushes and every other request.

Write the usual and the highest value of `cpuTimeMs` in issue #14.

If a run used too much, its `outcome` is `exceededCpu`, and **Metrics** counts it as **Exceeded CPU limit** under **Errors by outcome**. In Mavie, a test push from that run is normally **não enviado**. It can also have a time under **Recebido** but none under **Enviado**, if it was stopped just after sending.

---

## If something goes wrong

| What you see | What to do |
| --- | --- |
| The run says **Not deployed** | Fix the secret it names, then do part 4 again |
| The **deploy** step fails with `Authentication error` | Do 1C and 1D again. Check that the token is for `mavie` and says **Editor** |
| The **deploy** step says the Worker doesn't exist, or it can't create it | The app in Cloudflare must be called exactly `mavie`. Do 1B again, then 1D |
| Google says `redirect_uri_mismatch` | Compare the address in 2D with your app's address, letter by letter. Changes at Google can take a few minutes |
| Google says `access_denied`, or that the app is being tested | Add your address in 2C |
| Google says `invalid_client` | Save `GOOGLE_CLIENT_ID` again, then do part 4 |
| "Esta conta não tem acesso" | You chose another account, or `OWNER_EMAIL` is different from it |
| "Não consegui concluir a entrada" | Try once more. If it repeats, do 2D again from step 9, then part 4. You may need **Add secret** on the client's page to get a new one |
| "As notificações estão bloqueadas" | On the iPhone, open **Settings**, then **Notifications**, choose **Mavie** and turn on **Allow Notifications**. Then go back to Mavie |
| "No iPhone, as notificações só funcionam no app da Tela de Início" | You are in Safari. Open Mavie from the Home Screen |
| "Não sei se o teste foi enviado" | Try once more. If it repeats, look at the logs of `mavie` in Cloudflare for "Push not sent" |
| "Não consegui carregar" | Check your connection. If it repeats, open the last run in part 4 and look for **Deployed** |

To replace a value in GitHub, click the pencil next to its name and paste the new one. It reaches the app only after you do part 4 again.

<details>
<summary>Cloudflare has no "Hello World" starter, or no "Specified Workers"</summary>

GitHub can create the app itself, with a token that covers all the Workers in your account.

1. Skip 1B. In [Workers & Pages](https://dash.cloudflare.com/?to=/:account/workers-and-pages), find **Your subdomain**. Your app's address will be `https://mavie.` followed by it, for example `https://mavie.something.workers.dev`.
2. In 1D, choose **Entire Account** as the scope, then **Admin** for **Workers** and nothing else. If there is no such option, choose **Edit** for **Workers Scripts**.

After the first deployment, you can replace the token with one for `mavie` only.

</details>

<details>
<summary>Lost your phone, or think a value leaked?</summary>

- **Lost phone:** do 3B again with a new value, then part 4. That signs out every device.
- **Leaked Cloudflare token:** delete it in [Account API tokens](https://dash.cloudflare.com/?to=/:account/settings/api-tokens), then do 1D again.
- **Leaked Google secret:** open the client in 2D, add a new secret, save it, do part 4, then delete the old one.

</details>
