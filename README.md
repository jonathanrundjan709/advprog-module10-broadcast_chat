# Tutorial 2: Broadcast Chat

## 2.1. Original Code of Broadcast Chat

Berikut adalah hasil percobaan menjalankan satu server dan tiga client pada aplikasi broadcast chat.

![Server dengan tiga koneksi client](assets/tutorial-2-server.png)

![Client pertama menerima pesan broadcast](assets/tutorial-2-client-1.png)

![Client kedua menerima pesan broadcast](assets/tutorial-2-client-2.png)

![Client ketiga mengirim pesan](assets/tutorial-2-client-3.png)

Pada percobaan ini, server berjalan di `127.0.0.1:2000` dan menerima tiga koneksi client. Ketika salah satu client mengirim pesan `hai`, server menerima pesan tersebut lalu membroadcast-nya ke semua client yang sedang terhubung. Karena semua client berlangganan ke channel broadcast yang sama, pesan dari satu client dapat langsung muncul di client lain, termasuk client yang mengirim pesan tersebut.

## 2.2. Modifying the Websocket Port

Aplikasi ini menggunakan koneksi websocket dengan protokol `ws`. Pada client, alamat websocket didefinisikan melalui `Uri::from_static("ws://127.0.0.1:8080")`. Karena websocket adalah koneksi dua arah antara client dan server, perubahan port tidak cukup dilakukan di client saja. Server juga harus mendengarkan port yang sama, yaitu melalui `TcpListener::bind("127.0.0.1:8080")`.

Setelah port diubah dari `2000` menjadi `8080` pada sisi server dan client, aplikasi tetap berjalan dengan benar. Client tetap terhubung menggunakan protokol `ws`, lalu pesan yang dikirim dari satu client masih dapat diterima dan dibroadcast oleh server ke client lain.

## 2.3. Small Changes: Add Some Information to Client

Pada bagian ini, saya menambahkan informasi nama client pada output terminal client. Nama client diambil dari environment variable `CHAT_NAME`. Jika `CHAT_NAME` tidak diberikan, program akan memakai username komputer sebagai nilai default.

Perubahan ini dilakukan di sisi client karena informasi tersebut digunakan untuk memperjelas terminal mana yang sedang menerima pesan dari server. Format output client berubah dari:

```text
From server: ...
```

menjadi:

```text
<nama-client> - From server: ...
```

Dengan perubahan ini, saat beberapa client berjalan bersamaan, setiap terminal client lebih mudah dibedakan. Proses broadcast tetap sama: client mengirim pesan ke server, lalu server membagikan pesan tersebut ke semua client yang terhubung.

![Hasil modifikasi informasi client](assets/tutorial-2-client-info.png)

Untuk mencoba dengan nama client yang berbeda, client dapat dijalankan dengan `CHAT_NAME` berbeda pada tiap terminal, misalnya:

```bash
CHAT_NAME="Client 1" cargo run --bin client
CHAT_NAME="Client 2" cargo run --bin client
CHAT_NAME="Client 3" cargo run --bin client
```
