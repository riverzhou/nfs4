int sub_442370()
{
  int v0; // eax
  int v2; // [esp+4h] [ebp-4h]
  int v3; // [esp+4h] [ebp-4h]
  int v4; // [esp+4h] [ebp-4h]

  _wcpp_1_unwind_leave__19();
  v2 = sub_47EE80();
  *(_DWORD *)(v2 + 88) = sub_530080();
  if ( dword_7C4BEC == 1 )
    *(_DWORD *)(v2 + 88) = sub_530080();
  *(_DWORD *)(sub_47EE80() + 132) = sub_442130;
  v0 = sub_47EE80();
  *(_BYTE *)(v0 + 8) |= 0x80u;
  v3 = sub_47EE80();
  sub_4481B0();
  *(_DWORD *)(v3 + 268) = sub_5413D0;
  v4 = sub_47EE80();
  if ( dword_7C4BEC > 1 || dword_7C4BF4 == 1 || dword_7C4BF4 == 2 )
    *(_BYTE *)(v4 + 8) |= 1u;
  else
    *(_DWORD *)(v4 + 132) = sub_4420D0;
  return 0;
}
