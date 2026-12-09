use blockchyp;
use std::error::Error;

fn update_slide_show_example() -> Result<(), Box<dyn Error>> {
    // sample credentials
    let creds = blockchyp::APICredentials {
        api_key: "YOUR_API_KEY".to_string(),
        bearer_token: "YOUR_BEARER_TOKEN".to_string(),
        signing_key: "YOUR_SIGNING_KEY".to_string(),
    };

    // instantiate the client
    let client = blockchyp::Client::new(creds);

    let request = blockchyp::SlideShow{
        name: "Test Slide Show".to_string(),
        delay: 5,
        slides: Some(vec![
            blockchyp::Slide{
                media_id: "<MEDIA ID>".to_string(),
                ..Default::default()
            },

        ]),
        ..Default::default()
    };
    let (response, err) = client.update_slide_show(&request);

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
    update_slide_show_example()?;
    println!("Example completed successfully!");
    Ok(())
}
