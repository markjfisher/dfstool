use std::fs::File;
use std::io::Write;
use tempfile::tempdir;

#[test]
fn test_new_image_file_catalogue_entries_sorted_by_start_sector_descending() {
    let temp_dir = tempdir().unwrap();
    let manifest_dir = temp_dir.path();

    // Create three small content files with different sizes
    // to ensure they end up at different start sectors
    let file_a_path = manifest_dir.join("filea.bin");
    let file_b_path = manifest_dir.join("fileb.bin");
    let file_c_path = manifest_dir.join("filec.bin");

    let mut file_a = File::create(&file_a_path).unwrap();
    file_a.write_all(&[0u8; 256]).unwrap(); // 1 sector

    let mut file_b = File::create(&file_b_path).unwrap();
    file_b.write_all(&[0u8; 512]).unwrap(); // 2 sectors

    let mut file_c = File::create(&file_c_path).unwrap();
    file_c.write_all(&[0u8; 768]).unwrap(); // 3 sectors

    // Create manifest with files in non-sequential order by start sector
    // After sorting by FileSpec, they will be: filea, fileb, filec alphabetically
    // But we want to test that the catalogue sorting puts them in descending order by sector
    let manifest = dfstool::metadata::Manifest {
        version: Some(1),
        disc_title: Some("TEST".parse().unwrap()),
        disc_size: 800.try_into().unwrap(),
        boot_option: dfstool::dfs::BootOption::default(),
        cycle_number: dfstool::dfs::CycleNumber::default(),
        inf_files: vec![],
        files: vec![
            dfstool::metadata::File {
                file_name: "ZZZ".parse().unwrap(),
                directory: dfstool::dfs::Directory::ROOT,
                locked: false,
                load_address: dfstool::dfs::Address::ZERO,
                execution_address: dfstool::dfs::Address::ZERO,
                content_path: "filea.bin".into(),
                r#type: dfstool::metadata::FileType::Known(dfstool::metadata::KnownFileType::Other),
            },
            dfstool::metadata::File {
                file_name: "AAA".parse().unwrap(),
                directory: dfstool::dfs::Directory::ROOT,
                locked: false,
                load_address: dfstool::dfs::Address::ZERO,
                execution_address: dfstool::dfs::Address::ZERO,
                content_path: "fileb.bin".into(),
                r#type: dfstool::metadata::FileType::Known(dfstool::metadata::KnownFileType::Other),
            },
            dfstool::metadata::File {
                file_name: "MMM".parse().unwrap(),
                directory: dfstool::dfs::Directory::ROOT,
                locked: false,
                load_address: dfstool::dfs::Address::ZERO,
                execution_address: dfstool::dfs::Address::ZERO,
                content_path: "filec.bin".into(),
                r#type: dfstool::metadata::FileType::Known(dfstool::metadata::KnownFileType::Other),
            },
        ],
    };

    let output_path = manifest_dir.join("output.ssd");

    // Call new_image_file
    dfstool::new_image_file(&output_path, false, manifest_dir, manifest).unwrap();

    // Read the catalogue back
    let catalogues = dfstool::dfs::Catalogue::from_image_file(&output_path).unwrap();
    assert_eq!(catalogues.len(), 1);
    let catalogue = &catalogues[0];

    // Verify entries are sorted by start_sector in descending order
    // The files were added in order filea(256B, 1 sector, starts at sector 2),
    // fileb(512B, 2 sectors, starts at sector 3),
    // filec(768B, 3 sectors, starts at sector 5)
    // After sorting descending: filec (sector 5), fileb (sector 3), filea (sector 2)
    assert!(catalogue.entries.len() >= 3);

    let mut prev_sector = u16::MAX;
    for entry in &catalogue.entries {
        let sector = u16::from(entry.start_sector);
        assert!(
            sector <= prev_sector,
            "Entries not sorted descending: expected sector <= {} but got {}",
            prev_sector,
            sector
        );
        prev_sector = sector;
    }
}
