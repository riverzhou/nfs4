int __fastcall sub_4A0780(int a1, _BYTE *a2)
{
  __int64 v2; // rax
  char *v4; // esi
  char *v5; // edi
  char v6; // al
  char v7; // al
  int v8; // [esp+4h] [ebp-3Ch]
  char v9; // [esp+8h] [ebp-38h] BYREF
  float v10; // [esp+18h] [ebp-28h]
  _BYTE *v11; // [esp+2Ch] [ebp-14h]
  int v12; // [esp+30h] [ebp-10h]
  int v13; // [esp+34h] [ebp-Ch]
  int v14; // [esp+38h] [ebp-8h] BYREF
  int v15; // [esp+3Ch] [ebp-4h]

  v11 = a2;
  v12 = 0;
  sub_44FED0();
  if ( sub_451930() != 0 )
  {
    v13 = sub_4518E0();
  }
  else
  {
    v14 = sub_4A1620();
    if ( v14 >= 12 )
    {
      v2 = sub_530080(1);
      dword_72B654 = v2;
      sub_481E40(HIDWORD(v2));
      *v11 = 0;
      return 0;
    }
    memset_();
    v15 = sub_4534E0();
    v10 = (float)v15;
    strncpy_();
    v13 = sub_4522C0();
  }
  v4 = &v9;
  v5 = &byte_7C4B30;
  do
  {
    v6 = *v4;
    *v5 = *v4;
    if ( v6 == 0 )
      break;
    v7 = v4[1];
    v4 += 2;
    v5[1] = v7;
    v5 += 2;
  }
  while ( v7 != 0 );
  dword_7C4B80 = v8;
  sub_49F820(v10);
  *v11 = 1;
  sub_476730(&v14, &dword_7C4B80);
  dword_7C4CE0 = dword_68BE08;
  sub_477540();
  sub_4509D0();
  sub_5057A0();
  sub_450FC0();
  if ( v14 != 0 )
  {
    *(_DWORD *)(dword_5B86A4 + 96) = aMaincr_0;
    dword_7C4CDC = (int)unk_679522 >> 16;
    sub_477220();
    sub_4C2870();
    sub_5057A0();
  }
  else
  {
    dword_7C4CDC = 0;
    dword_7C4B40 = 0;
    dword_7C4B94 = 0;
    dword_682310 = 1;
    *(_DWORD *)(dword_5B86A4 + 96) = aCrShow_3;
    sub_464850();
  }
  return 5;
}
