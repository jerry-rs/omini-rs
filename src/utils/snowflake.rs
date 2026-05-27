use idgenerator::{IdGeneratorOptions, IdInstance};


// 这里还需要仔细思考，设置合理数值
pub(crate) fn next_id() -> Result<i64, idgenerator::OptionError> {
    let options = IdGeneratorOptions::new()
        .worker_id(1)
        .worker_id_bit_len(6)
        .seq_bit_len(10);
    IdInstance::init(options)?;
    Ok(IdInstance::next_id())
}

#[cfg(test)]
mod  tests{
    use super::*;
    #[test]
    fn test_next_id() {
        let id = next_id();
        eprintln!("{:?}",id);
        assert!(next_id().is_ok());
    }
}
