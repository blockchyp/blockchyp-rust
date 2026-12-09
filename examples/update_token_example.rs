use blockchyp;
use std::error::Error;

fn update_token_example() -> Result<(), Box<dyn Error>> {
    // sample credentials
    let creds = blockchyp::APICredentials {
        api_key: "YOUR_API_KEY".to_string(),
        bearer_token: "YOUR_BEARER_TOKEN".to_string(),
        signing_key: "YOUR_SIGNING_KEY".to_string(),
    };

    // instantiate the client
    let client = blockchyp::Client::new(creds);

    let request = blockchyp::UpdateTokenRequest{
        token: "<TOKEN>".to_string(),
        expiry_month: "12".to_string(),
        expiry_year: "2040".to_string(),
        ..Default::default()
    };
    let (response, err) = client.update_token(&request);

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
    update_token_example()?;
    println!("Example completed successfully!");
    Ok(())
}
