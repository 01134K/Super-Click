<p align="center">
  <img src="docs/assets/cover.png" alt="Super-Click: กดค้าง เลื่อน เสร็จ" width="100%" />
</p>

<p align="center">
  <b>กดค้าง เลื่อน เสร็จ</b><br>
  Super-Click เปิดวงแหวนเครื่องมือขึ้นมาใต้เมาส์ ทั้งรวมรูปเป็น PDF, AirDrop, บีบอัดไฟล์, คุมเพลง และอื่น ๆ ฟรี เร็ว และเป็นแอป Mac แท้ ๆ
</p>

<p align="center">
  <a href="../../releases/latest"><img src="https://img.shields.io/github/v/release/01134K/Super-Click?label=download&color=ffd21e" alt="Download"></a>
  <img src="https://img.shields.io/badge/macOS-13%2B-black?logo=apple" alt="macOS 13+">
  <img src="https://img.shields.io/badge/Apple%20Silicon%20%2B%20Intel-universal-555" alt="Universal">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-32d74b" alt="MIT"></a>
</p>

<p align="center">
  <a href="README.md">English</a> · <b>ภาษาไทย</b>
</p>

## ติดตั้งด้วยคำสั่งเดียว

เปิด **Terminal** แล้ววาง:

```bash
curl -fsSL https://raw.githubusercontent.com/01134K/Super-Click/main/install.sh | bash
```

คำสั่งนี้จะโหลดเวอร์ชันล่าสุด ติดตั้ง **Super-Click** ลงใน Applications แล้วเปิดให้ทันที ไม่มีคำเตือน "could not verify" อยากอัปเดตก็รันซ้ำได้ตลอด การตั้งค่าเดิมยังอยู่ครบ

<details>
<summary>ถอนการติดตั้ง</summary>

```bash
curl -fsSL https://raw.githubusercontent.com/01134K/Super-Click/main/install.sh | bash -s -- --uninstall
```

เติม `--purge` ต่อท้ายถ้าอยากลบการตั้งค่าด้วย
</details>

## ทำไมต้อง Super-Click?

- 🖱️ **ท่าเดียว ใช้ได้ทุกแอป** กดปุ่มกลางของเมาส์ค้างไว้ (หรือกด touchpad ด้วยสามนิ้วค้าง) วงแหวนจะขึ้นมาตรงที่เมาส์อยู่เลย
- 📄 **จัดการไฟล์ได้โดยไม่ต้องเปิดแอปไหน** เลือกไฟล์ใน Finder แล้วรวมเป็น PDF, AirDrop, บีบอัด หรือคัดลอก path ได้ทันที
- 🎯 **เลื่อนแล้วปล่อย** ช่องที่ชี้อยู่จะเด้งออกมา ปล่อยปุ่มก็ทำงานเลย ไม่ต้องเล็งเมนูเล็ก ๆ
- 🎵 **คุมเพลงและระบบ** เล่น/หยุด, เพลงถัดไป, จับภาพหน้าจอ, Mission Control, ล็อกหน้าจอ และอื่น ๆ
- 🔒 **ความเป็นส่วนตัวมาก่อน** ไม่ต้องมีบัญชี ไม่มีการติดตาม ไม่มี analytics ไฟล์ของคุณไม่ถูกอัปโหลดไปไหน ทุกอย่างทำงานบนเครื่อง
- 🪶 **เบาและเป็นแอป Mac แท้** เขียนด้วย Rust + Tauri ขนาดไม่กี่ MB อยู่บนแถบเมนู

## ความสามารถ

- **เปิดวงแหวน** ด้วยการกดปุ่มค้างครู่หนึ่ง (0.1–1 วินาที ตั้งเองได้) ระหว่างกดจะมีวงกลมค่อย ๆ เต็มรอบเมาส์ แล้ววงแหวนจะขยายออกมาจากตรงนั้น
  - **เมาส์:** ค่าเริ่มต้นคือปุ่มกลาง เปลี่ยนเป็นปุ่มย้อนกลับ ปุ่มไปข้างหน้า หรือปุ่มอื่นได้ แค่เลือก **กดปุ่มที่ต้องการ…** แล้วกดปุ่มนั้น
  - **Touchpad:** กดด้วยสามนิ้วค้างไว้
  - กดสั้น ๆ ยังเป็นคลิกปกติ กดสามนิ้วสั้น ๆ ยังเป็นคลิกซ้าย และขยับระหว่างกดก็ยังเป็นการลากตามปกติ การใช้งานเดิมจึงไม่เปลี่ยน
- **เลือกช่อง** ด้วยการเลื่อนเมาส์ไปทางนั้น ช่องจะเด้งออกมาและชื่อขึ้นตรงกลาง ปล่อยเพื่อใช้งาน หรือปล่อยตรงกลางเพื่อให้วงแหวนค้างไว้ให้คลิก หรือปิดไปเลย (ตั้งได้)
- **ไฟล์ที่เลือกใน Finder:**
  - **ทำเป็น PDF:** รวมรูป (JPG, PNG, HEIC…) และ PDF ที่เลือกเป็น PDF ไฟล์เดียว วางไว้ข้าง ๆ ตั้งชื่อตามไฟล์แรก เรียงตามชื่อ (`2.jpg` มาก่อน `10.jpg`)
  - **AirDrop:** เปิดหน้าต่าง AirDrop พร้อมไฟล์ที่เลือก
  - **บีบอัด:** ทำเป็น .zip ไว้ข้าง ๆ
  - **คัดลอก path:** คัดลอก path เต็มของไฟล์ บรรทัดละไฟล์
- **เพลง:** เพลงก่อนหน้า, เล่น/หยุด, เพลงถัดไป ใช้ได้กับทุกแอปที่กำลังเล่น
- **ระบบ:** Mission Control, แสดงเดสก์ท็อป, Spotlight, จับภาพหน้าจอ, ปิดเสียง และล็อกหน้าจอ
- **เปิด** แอป เว็บไซต์ หรือไฟล์/โฟลเดอร์
- **แจ้งเตือนเล็ก ๆ** ที่มุมจอบอกว่าทำอะไรไปแล้ว ("สร้าง PDF แล้ว: beach.pdf") หรือทำไม่ได้เพราะอะไร (ยังไม่ได้เลือกไฟล์, Finder ไม่ได้อยู่หน้าสุด…)
- **การตั้งค่า:** 2 ถึง 8 ช่อง เรียงได้ตามใจ มีวงแหวนตัวอย่างให้ดูทันที ทุกเมนูมีไอคอน และรายชื่อแอปแสดงไอคอนจริงของแต่ละแอป
- **ภาษาไทยและอังกฤษ**

## วิธีติดตั้งแบบอื่น

### โหลดไฟล์ .dmg แทน

อยากติดตั้งเอง?

โหลดไฟล์ `.dmg` ล่าสุดจาก [GitHub Releases](../../releases/latest) ไฟล์เดียวใช้ได้ทั้ง Mac ชิป Apple Silicon และ Intel แอปนี้ไม่ได้ผ่านการ notarize ของ Apple ครั้งแรก macOS จึงจะบล็อกทั้งไฟล์ `.dmg` และตัวแอป:

1. เปิดไฟล์ `.dmg` ถ้า macOS บอกว่า "could not verify" ให้กด **Done** แล้วไปที่ **System Settings → Privacy & Security** กด **Open Anyway**
2. ลาก **Super-Click** ไปใส่ **Applications** แล้วเปิด
3. macOS จะบล็อกแอปอีกครั้ง ให้กด **Open Anyway** ที่เดิม

หรือข้ามคำเตือนทั้งหมดด้วยการรันคำสั่งนี้ใน Terminal ก่อนเปิดไฟล์ `.dmg`:

```bash
xattr -d com.apple.quarantine ~/Downloads/Super-Click_*.dmg
```

### Build เอง

ต้องใช้ macOS 13 ขึ้นไป, Xcode Command Line Tools, [Rust](https://rustup.rs) และ Tauri CLI:

```bash
cargo install tauri-cli --version "^2" --locked
```

```bash
scripts/setup-signing.sh   # ครั้งเดียว: สร้าง certificate สำหรับ sign แอปในเครื่อง (ฟรี)
scripts/build.sh           # → target/release/bundle/macos/Super-Click.app
scripts/build.sh dmg       # ได้ → target/release/bundle/dmg/Super-Click_<version>_<arch>.dmg ด้วย
cargo test --workspace
```

## สิทธิ์ที่ใช้

| สิทธิ์ | ใช้ทำอะไร | ขอเมื่อไร |
|---|---|---|
| **Accessibility** | จับปุ่มเมาส์และการกดสามนิ้ว แล้วส่งคลิกสั้น ๆ ต่อให้แอปตามปกติ | จากไอคอนบนแถบเมนูหรือหน้าตั้งค่า |
| **Automation → Finder** | อ่านว่าเลือกไฟล์ไหนไว้ เพื่อใช้กับเครื่องมือไฟล์ | ครั้งแรกที่ใช้เครื่องมือไฟล์ |

ช่องเพลง ระบบ และเปิดแอป ไม่ต้องใช้สิทธิ์เพิ่ม Super-Click ถาม Finder แค่ว่าเลือกไฟล์ไหนอยู่ และถามเฉพาะตอนใช้เครื่องมือไฟล์เท่านั้น

## ทำงานอย่างไร

- **Rust + Tauri v2** เป็น Cargo workspace:
  - `crates/core`: logic ล้วน (การตั้งค่า, รูปทรงวงแหวน, state machine ของการกดค้าง/คลิก/ลาก) พร้อม unit test
  - `crates/platform-macos`: event tap ของเมาส์, การนับนิ้วบน touchpad, เครื่องมือไฟล์ และคำสั่งต่าง ๆ
  - `src-tauri`: ตัวแอป: แถบเมนู, หน้าต่างวงแหวนและแจ้งเตือน, คำสั่งของหน้าตั้งค่า
  - `ui/`: HTML, CSS และ JavaScript ธรรมดาของหน้าตั้งค่า วงแหวน และแจ้งเตือน วงแหวนตัวอย่างในหน้าตั้งค่าวาดด้วยโค้ดเดียวกับของจริง
- **การจับปุ่ม:** event tap จะกักการกดปุ่มไว้ก่อน ถ้าปล่อยเร็วหรือเมาส์ขยับ จะส่งการกดนั้นต่อให้แอปเห็นเป็นคลิกหรือการลากตามปกติ ถ้ากดค้างนานพอ วงแหวนจะเปิดแทน
- **สามนิ้ว:** จำนวนนิ้วบน touchpad อ่านจาก framework MultitouchSupport จึงแยกการกดสามนิ้วออกจากคลิกปกติได้
- **เครื่องมือไฟล์:** สร้าง PDF ด้วย PDFKit, บีบอัดด้วย `ditto`/`zip`, AirDrop ผ่าน `NSSharingService` และอ่านไฟล์ที่เลือกใน Finder ด้วย AppleScript

Super-Click ใช้ framework ส่วนตัวของ Apple (MultitouchSupport, MediaRemote) จึงขายบน Mac App Store ไม่ได้

## License

[MIT](LICENSE)
