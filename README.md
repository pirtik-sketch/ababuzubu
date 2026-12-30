# Ababuzubü

Windows için hafif, resmî olmayan Telegram istemcisi. Tamamı Rust: MTProto doğrudan
Rust'tan konuşulur, arayüzü Slint çizer. TDLib, Electron ve WebView yoktur.

[Oxigram](https://github.com/Timon2306/oxigram) (Timon2306, MIT) temel alınarak yapılmıştır.
Telegram ile bağlantılı değildir.

## Oxigram'dan farkları

- Türkçe arayüz (diğer dil: İngilizce)
- Birden fazla hesap: Ayarlar'dan eklenir, geçişte uygulama yeniden başlar ve yalnızca
  açık hesap çevrimiçi olur ([OrliGram](https://github.com/kuanysh228/OrliGram)'dan alındı)
- Sesli mesaj kaydetme
- Hareketli (.tgs) çıkartmalar, Telegram'ın kullandığı
  [tlottie](https://github.com/dkaraush/tlottie) ile
- GPU ile çizim varsayılan olarak açık (Ayarlar > Genel'den kapatılabilir)
- Sohbet listesinde yalnızca değişen satırlar yenilenir
- Güncelleyici ve Windows dışındaki paketleme kaldırıldı
- Komut paleti (Ctrl+P), mesaj çevirisi, sesli mesajda 1x / 1.5x / 2x hız, saf siyah tema ve
  vurgu renkleri, kişi engelleme, tüm sohbetleri okundu işaretleme

## Kısayollar

| Kısayol | İş |
| --- | --- |
| Ctrl+P | Komut paleti: sohbet veya komut ara |
| Ctrl+K / Ctrl+F | Sohbet listesinde / açık sohbette ara |
| Ctrl+Tab, Alt+↑↓ | Sohbetler arasında geç |
| Ctrl+B / I / E | Kalın / italik / kod |
| Ctrl+Shift+X / P | Üstü çizili / gizli metin |
| Ctrl+Shift+M | Açık sohbeti sessize al |
| Ctrl+L | Kilitle |

Henüz yok: aramalar, gizli sohbetler, hikâyeler, MTProto proxy.

## İlk açılış

1. https://my.telegram.org > **API development tools** bölümünden kendi `api_id` ve
   `api_hash` değerlerini al.
2. Uygulamaya gir, sonra telefon numaran veya QR koduyla oturum aç.

Anahtarlar ve oturum yalnızca bilgisayarında tutulur. Exe imzasız olduğu için SmartScreen
uyarabilir: **Ek bilgi > Yine de çalıştır**.

Exe'nin yanına `portable` adında boş bir dosya koyarsan tüm veriler o klasörde kalır.

## Derleme

GitHub: `oxigram` dalına her push'ta **Actions > Ababuzubu (Oxigram) Windows** çalışır.
Sonuç: `Ababuzubu-windows-x64` içindeki `Ababuzubu.exe`.

Yerelde, Windows ve kararlı Rust (MSVC) ile:

```sh
cargo run --release -p ababuzubu
```

## Lisans

[MIT](LICENSE) © Timon2306. Eklenen kitaplıkların lisansları: [THIRD_PARTY.md](THIRD_PARTY.md).
Arayüz Slint'in Royalty-free lisansıyla kullanılır.
