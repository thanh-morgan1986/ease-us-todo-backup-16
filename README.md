<h1 align="center">Ease Us Todo Backup 16 - System Backup and Disk Imaging on Windows 10/11</h1>

<p align="center"><i>Ease Us Todo Backup 16 is a backup and recovery program from EaseUS that images entire disks, clones drives, and restores single files from a backup archive. It is aimed at home users and small offices that want a scheduled, recoverable copy of their Windows machine without managing a server.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2ea44f?style=flat&labelColor=555" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-0a7ea4?style=flat&labelColor=555" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Ease Us Todo Backup 16 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://thanh-morgan1986.github.io/ease-us-todo-backup-16/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Ease Us Todo Backup 16

Ease Us Todo Backup 16 is a backup and disaster recovery application for Windows made by EaseUS, a company known for partition and data recovery utilities. What sets it apart from the backup tool bundled with Windows is that it works at the disk-image level rather than the file-history level, so it can capture the operating system, installed programs, and boot configuration in one archive that can be written back to a drive and booted from.

It was built for the case where a home PC or a small office workstation holds data that would be painful to rebuild from scratch: tax records, photo libraries, project files, a configured Windows install. On a typical machine it sits alongside antivirus and cloud sync rather than replacing them. Cloud sync protects the current version of a document; this program keeps dated snapshots of the whole system on a local or external drive, which is the copy you reach for when Windows will not start.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 7 SP1 (32 or 64-bit) | Windows 10 or 11, 64-bit |
| CPU | 500 MHz | 1 GHz dual-core or faster |
| RAM | 1 GB | 4 GB or more |
| Network | Not required for local backup | Internet connection for license activation and updates |
| Storage | 500 MB for installation | External drive or NAS with at least the size of the system disk |
| Recovery media | CD/DVD writer or a USB flash drive of 1 GB or more | USB 3.0 flash drive of 8 GB or more |

## What It Does

* Captures a full image of a disk or selected partitions, including the Windows system partition and its boot files.
* Records incremental and differential backups after the first full image, storing only changed blocks.
* Clones a hard drive or SSD to another drive of equal or larger capacity, including the partition layout.
* Creates a bootable WinPE recovery USB or disc so a backup can be restored on a machine that will not boot.
* Restores individual files and folders from inside a disk image without writing the whole image back.
* Schedules backups by daily, weekly, or monthly interval and can trigger one on system startup or shutdown.
* Mounts a backup image as a virtual drive letter so its contents can be browsed in File Explorer.

## Why It's Useful

The situation that sends most people looking for this kind of program is a machine that will not boot. A failed update, a corrupted driver, or a dying SSD leaves Windows unusable while the files on the drive are still intact. With a system image on an external disk and a recovery USB, the machine can be brought back to a working state in under an hour, without reinstalling Windows and every program one at a time.

It also covers the slower, quieter risk: a file overwritten or deleted weeks ago. Because incremental backups keep dated versions, an image taken before the mistake can be mounted and the single document copied out, without restoring the whole disk and losing everything written since. That is the workflow a cloud sync folder cannot provide, since sync keeps the latest version and propagates the deletion.

For anyone replacing a hard drive with an SSD, the cloning function avoids a full reinstall. The old drive is cloned to the new one, the new drive goes in, and Windows starts as it did before, with the same programs, licenses, and settings. It is the kind of job that would otherwise take an evening of reinstalling and reconfiguring.

## Getting Started

1. Download the installer from the EaseUS website, run it, and accept the license agreement. The free trial and the paid edition use the same installer, and the license key is entered later under the account menu.
2. Open the program and choose Backup from the left sidebar, then select System Backup so the Windows partition, EFI or system reserved partition, and recovery partition are all included by default.
3. Set the destination to an external drive or a folder on a NAS, not to the same physical disk being backed up, and give the task a name you will recognize later.
4. Click Schedule and set a weekly full backup plus daily incremental backups, then click Proceed to run the first full image immediately.
5. Open Tools > Create Emergency Disk and write a WinPE recovery USB. Test it once by booting from it, so you know the media works before you need it.
6. Return to the Home screen and confirm the task shows a completed backup with a timestamp and a size close to the used space on the system disk.

## Common Tasks

**Restore a single file from an image.** Open the Recovery section, select the backup task, and click Browse to mount the image as a virtual drive. Copy the file out through File Explorer, then unmount the drive from the same screen.

**Move Windows to a new SSD.** Connect the new drive, open Clone, pick the current system disk as the source and the new drive as the destination. Leave the option to optimize for SSD enabled, then shut down, swap the drives, and boot from the new one.

**Recover a machine that will not start.** Insert the emergency USB, boot from it through the BIOS boot menu, and choose Recovery from the WinPE interface. Select the most recent system image on the external drive and let it write back to the internal disk.

**Free up space by pruning old backups.** Open the backup task, go to Settings > Backup Scheme, and set a retention rule such as keeping the last five versions. Older incremental chains are removed at the next scheduled run.

## FAQ

### Does the emergency disk work on a machine with Secure Boot enabled?
Yes. The WinPE recovery media is signed and boots with Secure Boot on, provided the USB is created from the current version of the program. On older machines, disable Secure Boot in the firmware settings if the USB does not appear in the boot menu.

### Can a backup image be restored to a drive of a different size?
Yes, as long as the target drive is at least as large as the used space in the image. Restoring to a larger drive is supported and the extra space can be claimed afterward through Disk Management or the program's partition tools.

### What happens to scheduled backups if the external drive is disconnected?
The task fails and logs a missed run rather than writing the backup somewhere else. Reconnect the drive before the next scheduled time, or run the task manually from the Home screen to catch up.

### Does cloning a drive require the target to be empty?
Yes. Cloning overwrites the destination drive completely, including its partition table. Back up anything on the target drive before starting, and double-check that the source and destination are not the same physical disk.

## Notes

EaseUS and Todo Backup are trademarks of EaseUS Software. This page describes Ease Us Todo Backup 16 for Windows 10 and 11 and is not affiliated with or endorsed by EaseUS. Feature availability differs between the free trial and licensed editions.