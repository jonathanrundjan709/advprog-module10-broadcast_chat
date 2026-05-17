# Tutorial 2: Broadcast Chat

## 2.1. Original Code of Broadcast Chat

Berikut adalah hasil percobaan menjalankan satu server dan tiga client pada aplikasi broadcast chat.

![Server dengan tiga koneksi client](assets/tutorial-2-server.png)

![Client pertama menerima pesan broadcast](assets/tutorial-2-client-1.png)

![Client kedua menerima pesan broadcast](assets/tutorial-2-client-2.png)

![Client ketiga mengirim pesan](assets/tutorial-2-client-3.png)

Pada percobaan ini, server berjalan di `127.0.0.1:2000` dan menerima tiga koneksi client. Ketika salah satu client mengirim pesan `hai`, server menerima pesan tersebut lalu membroadcast-nya ke semua client yang sedang terhubung. Karena semua client berlangganan ke channel broadcast yang sama, pesan dari satu client dapat langsung muncul di client lain, termasuk client yang mengirim pesan tersebut.
