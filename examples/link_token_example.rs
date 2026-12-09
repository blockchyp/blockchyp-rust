use blockchyp;
use std::error::Error;

fn link_token_example() -> Result<(), Box<dyn Error>> {
    // sample credentials
    let creds = blockchyp::APICredentials {
        api_key: "YOUR_API_KEY".to_string(),
        bearer_token: "YOUR_BEARER_TOKEN".to_string(),
        signing_key: "YOUR_SIGNING_KEY".to_string(),
    };

    // instantiate the client
    let client = blockchyp::Client::new(creds);

    let request = blockchyp::LinkTokenRequest{
        token: "<TOKEN>".to_string(),
        customer_id: "<CUSTOMER ID>".to_string(),
        ..Default::default()
    };
    let (response, err) = client.link_token(&request);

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
    link_token_example()?;
    println!("Example completed successfully!");
    Ok(())
}
