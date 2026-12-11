int __usercall sub_4673B0@<eax>(int a1@<eax>)
{
  char *v1; // esi
  char *v2; // edi
  char v3; // al
  char v4; // al
  char *v5; // esi
  char *v6; // edi
  char v7; // al
  char v8; // al
  char *v9; // esi
  char *v10; // edi
  char v11; // al
  char v12; // al
  char *v13; // esi
  char *v14; // edi
  char v15; // al
  char v16; // al
  char *v18; // edi
  char *v19; // esi
  char v20; // al
  char v21; // al
  char *v22; // esi
  char *v23; // edi
  char v24; // al
  char v25; // al
  char *v26; // esi
  char *v27; // edi
  char v28; // al
  char v29; // al
  char *v30; // esi
  char *v31; // edi
  char v32; // al
  char v33; // al
  unsigned int v35; // [esp+8h] [ebp-8h] BYREF
  int v36; // [esp+Ch] [ebp-4h] BYREF

  if ( dword_686268 != 0 )
  {
    dword_826078();
    dword_686268 = 0;
  }
  switch ( dword_826080(&v35, &v36) )
  {
    case 0:
      v1 = aInitializing;
      v2 = (char *)&unk_683628;
      do
      {
        v3 = *v1;
        *v2 = *v1;
        if ( v3 == 0 )
          break;
        v4 = v1[1];
        v1 += 2;
        v2[1] = v4;
        v2 += 2;
      }
      while ( v4 != 0 );
      *(_DWORD *)(a1 + 412) = 0;
      goto LABEL_39;
    case 1:
      v5 = aVerifyingFileI;
      v6 = (char *)&unk_683628;
      do
      {
        v7 = *v5;
        *v6 = *v5;
        if ( v7 == 0 )
          break;
        v8 = v5[1];
        v5 += 2;
        v6[1] = v8;
        v6 += 2;
      }
      while ( v8 != 0 );
      *(_DWORD *)(a1 + 412) = 0;
      goto LABEL_39;
    case 2:
      v9 = aCheckingForUpd;
      v10 = (char *)&unk_683628;
      do
      {
        v11 = *v9;
        *v10 = *v9;
        if ( v11 == 0 )
          break;
        v12 = v9[1];
        v9 += 2;
        v10[1] = v12;
        v10 += 2;
      }
      while ( v12 != 0 );
      *(_DWORD *)(a1 + 412) = 0;
      goto LABEL_39;
    case 3:
      sprintf_(&unk_683628, "Downloading Updates %d/%d...", v36, v35);
      *(_DWORD *)(a1 + 412) = 100 * v36 / v35;
      goto LABEL_39;
    case 4:
      v13 = aInstallingUpda;
      v14 = (char *)&unk_683628;
      do
      {
        v15 = *v13;
        *v14 = *v13;
        if ( v15 == 0 )
          break;
        v16 = v13[1];
        v13 += 2;
        v14[1] = v16;
        v14 += 2;
      }
      while ( v16 != 0 );
      *(_DWORD *)(a1 + 412) = 100;
      goto LABEL_39;
    case 5:
      *(_DWORD *)(a1 + 412) = 100;
      dword_826074(0);
      dword_686040();
      goto LABEL_39;
    case 7:
      dword_825820 = 4;
      sub_466D50();
      dword_826074(0);
      return 10;
    case 8:
      v18 = (char *)&unk_6833E0;
      v19 = (char *)sub_530080();
      do
      {
        v20 = *v19;
        *v18 = *v19;
        if ( v20 == 0 )
          break;
        v21 = v19[1];
        v19 += 2;
        v18[1] = v21;
        v18 += 2;
      }
      while ( v21 != 0 );
      goto LABEL_38;
    case 9:
      v22 = aTransmissionEr;
      v23 = (char *)&unk_6833E0;
      do
      {
        v24 = *v22;
        *v23 = *v22;
        if ( v24 == 0 )
          break;
        v25 = v22[1];
        v22 += 2;
        v23[1] = v25;
        v23 += 2;
      }
      while ( v25 != 0 );
      goto LABEL_38;
    case 10:
      v26 = aDiskFullPlease;
      v27 = (char *)&unk_6833E0;
      do
      {
        v28 = *v26;
        *v27 = *v26;
        if ( v28 == 0 )
          break;
        v29 = v26[1];
        v26 += 2;
        v27[1] = v29;
        v27 += 2;
      }
      while ( v29 != 0 );
      goto LABEL_38;
    default:
      v30 = aUnknownError;
      v31 = (char *)&unk_6833E0;
      do
      {
        v32 = *v30;
        *v31 = *v30;
        if ( v32 == 0 )
          break;
        v33 = v30[1];
        v30 += 2;
        v31[1] = v33;
        v31 += 2;
      }
      while ( v33 != 0 );
LABEL_38:
      dword_683444 = (int)&unk_6833E0;
      sub_481E40(0);
LABEL_39:
      if ( dword_7C3C10 != 0 )
        byte_683A28 = 0;
      return 0;
  }
}
