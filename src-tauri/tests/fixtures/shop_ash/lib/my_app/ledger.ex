defmodule MyApp.Ledger do
  use Ash.Domain

  resources do
    resource MyApp.Ledger.Journal do
      define :settle, action: :post, args: [:amount]
    end
  end

  typescript_rpc do
    resource MyApp.Ledger.Journal do
      rpc_action :post_journal, :post
    end
  end
end
