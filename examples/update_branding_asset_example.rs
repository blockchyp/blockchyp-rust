use blockchyp;
use std::error::Error;

fn update_branding_asset_example() -> Result<(), Box<dyn Error>> {
    // sample credentials
    let creds = blockchyp::APICredentials {
        api_key: "YOUR_API_KEY".to_string(),
        bearer_token: "YOUR_BEARER_TOKEN".to_string(),
        signing_key: "YOUR_SIGNING_KEY".to_string(),
    };

    // instantiate the client
    let client = blockchyp::Client::new(creds);

    let request = blockchyp::BrandingAsset{
        media_id: "<MEDIA ID>".to_string(),
        padded: true,
        ordinal: 10,
        start_date: "01/06/2021".to_string(),
        start_time: "14:00".to_string(),
        end_date: "11/05/2024".to_string(),
        end_time: "16:00".to_string(),
        notes: "Test Branding Asset".to_string(),
        preview: false,
        enabled: true,
        ..Default::default()
    };
    let (response, err) = client.update_branding_asset(&request);

    if let Some(e) = err {
        eprintln!("Unexpected error occurred: {:?}", e);
        return Err(e)
    }

    if response.success {
		println!("Success");
	}

    println!("Response: {:?}", response);
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    update_branding_asset_example()?;
    println!("Example completed successfully!");
    Ok(())
}
