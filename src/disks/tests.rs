use super::*;

#[test]
fn the_disk_with_the_system_is_listed_with_its_size() {
    let disks = list();
    let system = if cfg!(windows) { r"C:\" } else { "/" };
    // A container has no disk of its own.
    if cfg!(target_os = "linux") && disks.is_empty() {
        return;
    }
    let disk = disks.iter().find(|disk| disk.path == std::path::Path::new(system));
    let disk = disk.unwrap_or_else(|| panic!("{system} is missing in {disks:?}"));
    assert!(!disk.name.is_empty());
    assert!(disk.total > 0 && disk.free <= disk.total, "{disk:?}");
}

#[cfg(not(any(target_os = "macos", windows)))]
#[test]
fn only_disks_that_people_use_are_taken_from_the_list_of_the_kernel() {
    let mounts = br"/dev/sda2 / ext4 rw 0 0
/dev/sda1 /boot/efi vfat rw 0 0
/dev/sda3 /home ext4 rw 0 0
proc /proc proc rw 0 0
/dev/loop3 /snap/core/1 squashfs ro 0 0
/dev/sdb1 /media/ada/My\040Disk exfat rw 0 0
/dev/sdb1 /media/ada/My\040Disk exfat rw 0 0
/dev/sdc1 /run/media/ada/\134odd ext4 rw 0 0
broken";
    let expected = ["/", "/home", "/media/ada/My Disk", r"/run/media/ada/\odd"];
    assert_eq!(system::mount_points(mounts), expected.map(PathBuf::from));
}
