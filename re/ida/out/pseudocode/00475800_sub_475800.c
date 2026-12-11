char *sub_475800()
{
  char *v0; // edi
  char *v1; // esi
  char v2; // al
  char v3; // al
  char *v4; // esi
  char *v5; // edi
  char v6; // al
  char v7; // al

  v0 = byte_689E90;
  v1 = (char *)sub_4FC9D0();
  do
  {
    v2 = *v1;
    *v0 = *v1;
    if ( v2 == 0 )
      break;
    v3 = v1[1];
    v1 += 2;
    v0[1] = v3;
    v0 += 2;
  }
  while ( v3 != 0 );
  v4 = aDataPlacViv;
  sub_4A0540();
  v5 = &byte_689E90[strlen(byte_689E90)];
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
  return byte_689E90;
}
