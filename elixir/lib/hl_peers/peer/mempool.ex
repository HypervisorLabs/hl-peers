defmodule HlPeers.Peer.Mempool do
  @moduledoc """
  Does this peer serve the mempool? (`CLIENT_SPEC.md` §3.2.)

  🔴 `serves: nil` is **unknown**, not "no". An all-`nil` struct
  means the whole object is unknown, and is what a peer from an older server
  that omits the key decodes to.

  `serves: true` means the peer was seen sending mempool transactions in the
  last 7 days. It changes at most once an hour.

  `verdict`, `last_confirmed`, `last_attempted` and `last_tx_seen` are
  deprecated: the API always sends them as `null`. They stay only so that older
  code keeps working.

  Unknown keys inside the object are ignored.
  """

  @type t :: %__MODULE__{
          serves: boolean() | nil,
          verdict: String.t() | nil,
          last_confirmed: DateTime.t() | nil,
          last_attempted: DateTime.t() | nil,
          last_tx_seen: DateTime.t() | nil
        }

  defstruct [
    :serves,
    :verdict,
    :last_confirmed,
    :last_attempted,
    :last_tx_seen
  ]

  @known ~w(last_attempted last_confirmed last_tx_seen serves verdict)

  @doc "The wire keys this struct models."
  @spec known_fields() :: [String.t()]
  def known_fields, do: @known

  @doc """
  Decodes the object; a missing or non-object value is the all-`nil` struct.

      iex> HlPeers.Peer.Mempool.from_map(nil)
      %HlPeers.Peer.Mempool{}
  """
  @spec from_map(term()) :: t()
  def from_map(map) when is_map(map) do
    %__MODULE__{
      serves: map["serves"],
      verdict: map["verdict"],
      last_confirmed: HlPeers.Peer.timestamp(map["last_confirmed"]),
      last_attempted: HlPeers.Peer.timestamp(map["last_attempted"]),
      last_tx_seen: HlPeers.Peer.timestamp(map["last_tx_seen"])
    }
  end

  def from_map(_absent), do: %__MODULE__{}
end
