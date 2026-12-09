use blockchyp;
use std::error::Error;

fn tc_delete_template_example() -> Result<(), Box<dyn Error>> {
    // sample credentials
    let creds = blockchyp::APICredentials {
        api_key: "YOUR_API_KEY".to_string(),
        bearer_token: "YOUR_BEARER_TOKEN".to_string(),
        signing_key: "YOUR_SIGNING_KEY".to_string(),
    };

    // instantiate the client
    let client = blockchyp::Client::new(creds);

    let request = blockchyp::TermsAndConditionsTemplateRequest{
        template_id: "<TEMPLATE ID>".to_string(),
        ..Default::default()
    };
    let (response, err) = client.tc_delete_template(&request);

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
    tc_delete_template_example()?;
    println!("Example completed successfully!");
    Ok(())
}
