#[cfg(test)]
mod tests {
    use crate::bitwarden::get_bitwarden_item;
    use crate::executor::VaultError;

    // Note: To truly test this without the 'bw' binary, 
    // we would typically use a mockable executor. 
    // Here we provide the structure for the integration test.

    #[tokio::test]
    async fn test_bitwarden_parsing() {
        // In a real integration test, we'd ensure 'bw' is installed
        // or mock the command execution.
        let result = get_bitwarden_item("non-existent-id").await;
        
        match result {
            Err(VaultError::ExecutionError(_)) => (), // Expected if 'bw' not in path
            Err(VaultError::NotAuthenticated) => (),
            _ => panic!("Unexpected result: {:?}", result),
        }
    }
}
